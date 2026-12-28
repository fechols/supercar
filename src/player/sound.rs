//! Zeus Web Audio graph. One multi-channel worklet feeds a mono HRTF
//! panner per emitter. Apply the linked stereo limiter after summing ears.
//! The SDK's high-level stereo worklet has no splitter or panner API.
use crate::{
    motor::limit,
    race::Race,
    spatial::{self, Block, Controls, PLANES, QUANTUM, Synth},
};
use std::{
    ffi::{CString, c_void},
    future::poll_fn,
    sync::atomic::{AtomicU32, Ordering::Relaxed},
    task::{Poll, Waker},
};
use zeus::{Error, Result, sys::*};

// Only the worklet reads these scalar controls. No graph calls, allocations
// or locks in either real-time callback.
static MIX: [[AtomicU32; 4]; PLANES] = [const { [const { AtomicU32::new(0) }; 4] }; PLANES];

unsafe extern "C" fn render(
    _: *const f32,
    output: *mut f32,
    _: *const WAAudioWorkletGlobalScope,
    state: *mut c_void,
) -> bool {
    let values = std::array::from_fn(|i| {
        let [level, pitch, load, voice] = &MIX[i];
        Controls {
            level: f32::from_bits(level.load(Relaxed)),
            pitch: f32::from_bits(pitch.load(Relaxed)),
            load: f32::from_bits(load.load(Relaxed)),
            voice: voice.load(Relaxed) as usize,
        }
    });
    // One output port, PLANES contiguous planes of 128 floats. The SDK
    // calls this on one thread until it hands the box to destroy().
    unsafe { (&mut *state.cast::<Synth>()).render(&values, &mut *output.cast::<Block>()) };
    true
}
unsafe extern "C" fn destroy(state: *mut c_void) {
    unsafe { drop(Box::from_raw(state.cast::<Synth>())) }
}
unsafe extern "C" fn master(
    input: *const f32,
    output: *mut f32,
    _: *const WAAudioWorkletGlobalScope,
    _: *mut c_void,
) -> bool {
    // The default port layout gives disjoint 128-frame stereo buffers.
    let (input, output) = unsafe {
        (
            &*input.cast::<[[f32; QUANTUM]; 2]>(),
            &mut *output.cast::<[[f32; QUANTUM]; 2]>(),
        )
    };
    for i in 0..QUANTUM {
        [output[0][i], output[1][i]] = limit([input[0][i], input[1][i]]);
    }
    true
}

// Keep the raw context alive across async decodes. Zeus releases all of
// its nodes, parameters, buffers and worklet threads with the context.
struct Context(WAAudioContext);
impl Drop for Context {
    fn drop(&mut self) {
        unsafe { waRelease(self.0.cast()) }
    }
}
fn checked<T>(p: *mut T) -> Result<*mut T> {
    if p.is_null() {
        Err(Error(WEB_REFUSED))
    } else {
        Ok(p)
    }
}

// The typed SDK promises hide the raw handles needed to wire this graph.
async fn resolve<T>(p: WebPromise, take: unsafe extern "C" fn(WebPromise) -> T) -> Result<T> {
    struct Pending(WebPromise);
    impl Drop for Pending {
        fn drop(&mut self) {
            unsafe { webPromiseRelease(self.0) }
        }
    }
    unsafe extern "C" fn wake(_: WebPromise, data: *mut c_void) {
        let waker = unsafe { Box::from_raw(data.cast::<Waker>()) };
        waker.wake();
    }
    let pending = Pending(checked(p)?);
    let mut registered = false;
    poll_fn(|cx| unsafe {
        let p = pending.0;
        if webPromiseGetState(p) == WEB_PENDING {
            if !registered {
                let data = Box::into_raw(Box::new(cx.waker().clone()));
                if !webPromiseThen(p, Some(wake), data.cast()) {
                    drop(Box::from_raw(data));
                    return Poll::Ready(Err(Error(WEB_QUOTA)));
                }
                registered = true;
            }
            Poll::Pending
        } else {
            let e = webPromiseGetError(p);
            Poll::Ready(if e == WEB_OK {
                Ok(take(p))
            } else {
                Err(Error(e))
            })
        }
    })
    .await
}
struct Panner {
    coords: [WAAudioParam; 3],
    last: [f32; 3],
}
fn graph(ctx: WAAudioContext) -> Result<Vec<Panner>> {
    const CHANNELS: u32 = PLANES as u32;
    const {
        assert!(CHANNELS <= 32);
    }
    unsafe {
        let options = WAAudioWorkletNodeOptions {
            numberOfInputs: 0,
            numberOfOutputs: 1,
            channelCount: 1,
            outputChannelCount: CHANNELS,
        };
        let state = Box::into_raw(Box::new(Synth::default())).cast();
        let src = waAudioWorkletNodeCreateOwned(ctx, &options, Some(render), state, Some(destroy));
        if src.is_null() {
            destroy(state);
            return Err(Error(WEB_REFUSED));
        }
        let splitter = checked(waBaseAudioContextCreateChannelSplitter(ctx, CHANNELS))?;
        let bus = checked(waAudioWorkletNodeCreate(
            ctx,
            std::ptr::null(),
            Some(master),
            std::ptr::null_mut(),
        ))?;
        let mut panners = Vec::with_capacity(PLANES);
        for i in 0..CHANNELS {
            let node = checked(waBaseAudioContextCreatePanner(ctx))?;
            waPannerNodeSetPanningModel(node, WAPanningModelType_HRTF);
            if waPannerNodeGetPanningModel(node) != WAPanningModelType_HRTF {
                return Err(Error(WEB_REFUSED));
            }
            // Attenuation already depends on the emitter type in emitters().
            waPannerNodeSetRolloffFactor(node, 0.);
            let coords = [
                checked(waPannerNodeGetPositionX(node))?,
                checked(waPannerNodeGetPositionY(node))?,
                checked(waPannerNodeGetPositionZ(node))?,
            ];
            waAudioNodeConnect(splitter, node, i, 0);
            waAudioNodeConnect(node, bus, 0, 0);
            panners.push(Panner {
                coords,
                last: [0.; 3],
            });
        }
        waAudioNodeConnect(src, splitter, 0, 0);
        waAudioNodeConnect(bus, waBaseAudioContextGetDestination(ctx), 0, 0);
        Ok(panners)
    }
}
pub struct Sound {
    ctx: Context,
    panners: Vec<Panner>,
    media: WAAudioNode,
    volume: WAAudioParam,
    last_volume: f32,
    clips: Vec<WAAudioBuffer>,
    playing: Option<WAAudioNode>,
    last: usize,
    started: f32,
}
impl Sound {
    pub async fn new() -> Result<Self> {
        let context = resolve(
            unsafe { waAudioContextCreateAsync() },
            webPromiseTakeAudioContext,
        )
        .await?;
        let ctx = Context(checked(context)?);
        let mut clips = vec![];
        for i in 0..9 {
            let name = if i == 8 {
                String::from("title.ogg")
            } else {
                format!("review{i}.ogg")
            };
            let url = CString::new(name).unwrap();
            let encoded = resolve(
                unsafe { fetchArrayBuffer(url.as_ptr()) },
                webPromiseTakeBuffer,
            )
            .await?;
            let decode = unsafe { waBaseAudioContextDecodeAudioData(context, encoded) };
            let clip = resolve(decode, webPromiseTakeAudioBuffer).await;
            unsafe { webBufferRelease(encoded) };
            clips.push(checked(clip?)?);
        }
        let panners = graph(context)?;
        let media = checked(unsafe { waBaseAudioContextCreateGain(context) })?;
        let volume = checked(unsafe { waGainNodeGetGain(media) })?;
        unsafe {
            waAudioNodeConnect(media, waBaseAudioContextGetDestination(context), 0, 0);
        }
        resolve(
            unsafe { waAudioContextResume(context) },
            webPromiseGetNumber,
        )
        .await?;
        Ok(Self {
            ctx,
            panners,
            media,
            volume,
            last_volume: 1.,
            clips,
            playing: None,
            last: 99,
            started: 0.,
        })
    }

    pub fn update(
        &mut self,
        music: usize,
        race: Option<&Race>,
        cameras: [usize; 2],
        time: f32,
        mix: [u8; 6],
        steady: bool,
    ) {
        let volume = mix[if music == 8 { 4 } else { 5 }] as f32 / 10.;
        if self.last_volume != volume {
            unsafe { waAudioParamSetValue(self.volume, volume) };
            self.last_volume = volume;
        }
        if self.last != music || (music == 8 && time - self.started > 47.98) {
            // Music and the Annual's narration have no position in the world.
            unsafe {
                if let Some(source) = self.playing.take() {
                    waAudioScheduledSourceNodeStop(source, 0.);
                    waRelease(source.cast());
                }
                if let Some(&clip) = self.clips.get(music) {
                    let ctx = self.ctx.0;
                    if let Ok(source) = checked(waBaseAudioContextCreateBufferSource(ctx)) {
                        waAudioBufferSourceNodeSetBuffer(source, clip);
                        waAudioNodeConnect(source, self.media, 0, 0);
                        waAudioScheduledSourceNodeStart(source, 0.);
                        self.playing = Some(source);
                    }
                }
            }
            self.started = time;
            self.last = music;
        }
        let mut inputs = race
            .map(|r| spatial::emitters_for_view(r, cameras, steady))
            .unwrap_or_default();
        spatial::apply_mix(&mut inputs, race.map_or(0, |r| r.drivers.len()), mix);
        for ((panner, slot), input) in self.panners.iter_mut().zip(&MIX).zip(inputs) {
            let Controls {
                level,
                pitch,
                load,
                voice,
            } = input.sound;
            // Leave the last direction intact for the decaying tail.
            if level > 0. || load > 0. {
                for (i, x) in input.position.to_array().into_iter().enumerate() {
                    if (x - panner.last[i]).abs() > 0.001 {
                        unsafe { waAudioParamSetValue(panner.coords[i], x) };
                        panner.last[i] = x;
                    }
                }
                slot[1].store(pitch.to_bits(), Relaxed);
                slot[3].store(voice as u32, Relaxed);
            }
            slot[2].store(load.to_bits(), Relaxed);
            slot[0].store(level.to_bits(), Relaxed);
        }
    }
}
