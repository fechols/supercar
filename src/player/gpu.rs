//! Instanced scenery and vehicles. Reuse the visible transforms in the local
//! sun depth passes so animated wheels and the body cast the same silhouette.
#![allow(unsafe_op_in_unsafe_fn)]
mod retro;
use crate::shadow::{Bounds, Cascades, FAR, NEAR};
use glam::{Mat4, Vec3};
use std::{mem::size_of_val, ptr::null};
use zeus::{Result, gpu::Screen, sys::*};
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub p: [f32; 3],
    pub uv: [f32; 2],
    pub rgba: u32,
}
pub const WHITE: [f32; 2] = [0.94, 0.44];
pub fn rgba(c: u32) -> u32 {
    u32::from_le_bytes([
        (c >> 16) as u8,
        (c >> 8) as u8,
        c as u8,
        if c <= 0xffffff { 255 } else { (c >> 24) as u8 },
    ])
}
pub fn rgb(c: u32) -> Vec3 {
    Vec3::new(
        (c >> 16 & 255) as f32,
        (c >> 8 & 255) as f32,
        (c & 255) as f32,
    ) / 255.
}
impl Vertex {
    pub fn at(p: Vec3, uv: [f32; 2], c: u32) -> Self {
        Self {
            p: p.to_array(),
            uv,
            rgba: rgba(c),
        }
    }
}
pub type Mesh = Vec<Vertex>;
#[derive(Default, Copy, Clone, PartialEq)]
pub struct Range {
    pub start: u32,
    pub count: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct Instance {
    m: [f32; 16],
    tint: [f32; 4],
    fog: [f32; 4],
    light: [f32; 16],
    cascade: [f32; 4],
    lamp: [f32; 4],
    beam: [f32; 4],
}
impl Instance {
    fn new(mat: Mat4, tint: Vec3, fog: [f32; 4]) -> Self {
        Self {
            m: mat.to_cols_array(),
            tint: tint.extend(1.).to_array(),
            fog,
            light: [0.; 16],
            cascade: [0.; 4],
            lamp: [0.; 4],
            beam: [0.; 4],
        }
    }
}
pub const FULL: [u32; 4] = [0, 0, 1280, 720];
pub const SHADOW_SIZES: [(u32, u32); 2] = [(512, 512), (1024, 1204)];
pub const FAR_SIZES: [u32; 2] = [256, 512];
const MAPS_PER_CASCADE: usize = 4;
const EFFECTS: usize = 2 + 2 * MAPS_PER_CASCADE;
const GROUP_COUNT: usize = EFFECTS + 1;
#[derive(Clone, Copy, Default, PartialEq)]
pub enum PageTexture {
    #[default]
    Base,
    Scenery,
    Interior,
    Annual,
}
#[derive(Clone, Copy, Default, PartialEq)]
struct Style {
    sheet: PageTexture,
    cabin: bool,
    fx: bool,
}
struct Draw {
    style: Style,
    cast: u8,
    view: [u32; 4],
    ui: bool,
    range: Range,
    depth: Range,
    first: u32,
    n: u32,
    mirror: bool,
    map: Option<usize>,
    hidden: bool,
}
#[derive(Default)]
pub struct Batch {
    pub access: crate::controls::Access,
    pub keyboard: bool,
    pub layouts: [crate::controls::Layout; 2],
    pub second: bool,
    pub ui: Mesh,
    transforms: Vec<Instance>,
    draws: Vec<Draw>,
    pub view: [u32; 4],
    // Only scenes with this boundary need the two Super Retro passes.
    upscale_after: Option<usize>,
    pub split: bool,
    pub mirror: bool,
    pub light: Option<(usize, Cascades)>,
    pub far_level: usize,
    pub hidden: bool,
    pub sheet: PageTexture,
    pub cabin: bool,
    pub paint: bool,
    pub headlights: Option<(Vec3, Vec3, f32)>,
}
impl Batch {
    pub fn reset(&mut self) {
        self.view = FULL;
        self.upscale_after = None;
        self.split = false;
        self.ui.clear();
        self.transforms.clear();
        self.draws.clear();
        self.mirror = false;
        self.light = None;
        self.hidden = false;
        self.sheet = PageTexture::Base;
        self.cabin = false;
        self.paint = false;
        self.headlights = None;
    }
    pub fn upscale_scene(&mut self) {
        self.upscale_after = Some(self.draws.len());
    }
    pub fn coverage(&self, model: Mat4, bounds: Bounds) -> u8 {
        self.light
            .as_ref()
            .map_or(0, |(_, light)| light.coverage(model, bounds))
    }
    pub fn object(
        &mut self,
        r: Range,
        view: Mat4,
        model: Mat4,
        tint: Vec3,
        fog: [f32; 4],
        cast: u8,
    ) {
        self.with_depth(r, r, view, model, tint, fog, cast)
    }
    // A close rival can use its complete mid-distance silhouette for both
    // maps. An empty range receives shadows without adding another caster.
    pub fn with_depth(
        &mut self,
        r: Range,
        depth: Range,
        view: Mat4,
        model: Mat4,
        tint: Vec3,
        fog: [f32; 4],
        cast: u8,
    ) {
        if r.count == 0 {
            return;
        }
        let mut t = Instance::new(view * model, tint, fog);
        let style = Style {
            sheet: self.sheet,
            cabin: self.cabin,
            fx: false,
        };
        if self.paint {
            t.tint[3] = -1.;
        }
        if let Some((origin, forward, power)) = self.headlights {
            let inv = model.inverse();
            let scale = model.x_axis.truncate().length();
            t.lamp = inv.transform_point3(origin).extend(power).to_array();
            t.beam = inv
                .transform_vector3(forward)
                .normalize_or_zero()
                .extend(scale)
                .to_array();
        }
        let map = self.light.filter(|_| cast != 0).map(|(i, light)| {
            t.cascade = light.wide;
            t.light = (light.sun * model).to_cols_array();
            i
        });
        let cast = if depth.count == 0 { 0 } else { cast };
        if self.hidden && cast == 0 {
            return;
        }
        let first = self.transforms.len() as u32;
        self.transforms.push(t);
        if let Some(d) = self.draws.last_mut() {
            if !d.ui
                && d.style == style
                && d.view == self.view
                && d.range == r
                && d.depth == depth
                && d.mirror == self.mirror
                && d.map == map
                && d.cast == cast
                && d.hidden == self.hidden
            {
                d.n += 1;
                return;
            }
        }
        self.draws.push(Draw {
            style,
            view: self.view,
            ui: false,
            cast,
            range: r,
            depth,
            first,
            n: 1,
            mirror: self.mirror,
            map,
            hidden: self.hidden,
        });
    }
    // Count submitted geometry in scripted trials without timing the GPU or
    // reading back the depth buffers. Includes the mirror and both players.
    pub fn report(&self) {
        let mut triangles = [0u32; 4];
        let mut calls = 0;
        if self.upscale_after.is_some() {
            // FXAA and pixel doubling each submit one fullscreen triangle.
            triangles[1] += 2;
            calls += 2;
        }
        for d in &self.draws {
            let n = d.n * d.range.count / 3;
            if !d.hidden {
                calls += 1;
                triangles[d.ui as usize] += n;
            }
            let n = d.n * d.depth.count / 3;
            if d.cast & NEAR != 0 {
                calls += 1;
                triangles[2] += n;
            }
            if d.cast & FAR != 0 {
                calls += 1;
                triangles[3] += n;
            }
        }
        zeus::log(&format!(
            "Scene calls={calls} opaque={} overlay={} near={} far={} triangles",
            triangles[0], triangles[1], triangles[2], triangles[3]
        ));
    }
    pub fn overlay(&mut self, start: usize) {
        self.dynamic(
            start,
            Mat4::from_translation(Vec3::new(-1., 1., 0.))
                * Mat4::from_scale(Vec3::new(2. / 1280., -2. / 720., 1.)),
            false,
        );
    }
    pub fn effects(&mut self, start: usize, vp: Mat4) {
        self.dynamic(start, vp, true);
    }
    fn dynamic(&mut self, start: usize, mat: Mat4, fx: bool) {
        let n = self.ui.len() - start;
        if n == 0 {
            return;
        }
        self.draws.push(Draw {
            style: Style {
                sheet: self.sheet,
                cabin: false,
                fx,
            },
            view: self.view,
            ui: true,
            cast: 0,
            depth: Range::default(),
            range: Range {
                start: start as u32,
                count: n as u32,
            },
            first: self.transforms.len() as u32,
            n: 1,
            mirror: self.mirror,
            map: None,
            hidden: false,
        });
        self.transforms.push(Instance::new(mat, Vec3::ONE, [0.; 4]));
    }
}
pub fn append(dst: &mut Mesh, v: &[Vertex]) -> Range {
    let start = dst.len() as u32;
    dst.extend_from_slice(v);
    Range {
        start,
        count: v.len() as u32,
    }
}
const FORMAT: u32 = WGPUTextureFormat_RGBA8Unorm;
const DEPTH: u32 = WGPUTextureFormat_Depth24Plus;
const LIGHT_DEPTH: u32 = WGPUTextureFormat_Depth16Unorm;
#[derive(Copy, Clone, PartialEq)]
enum Pass {
    World,
    Overlay,
    Hud,
    Effects,
    Sun,
    Depth,
    Post,
}
unsafe fn shader(d: WGPUDevice, code: &[u8]) -> WGPUShaderModule {
    let src = WGPUShaderSourceSPIRV {
        chain: WGPUChainedStruct {
            sType: WGPUSType_ShaderSourceSPIRV,
            ..Default::default()
        },
        codeSize: (code.len() / 4) as u32,
        code: code.as_ptr().cast(),
    };
    wgpuDeviceCreateShaderModule(
        d,
        &WGPUShaderModuleDescriptor {
            nextInChain: &src.chain as *const _ as *mut _,
            ..Default::default()
        },
    )
}
async unsafe fn pipeline(
    d: WGPUDevice,
    vs: WGPUShaderModule,
    fs: WGPUShaderModule,
    kind: Pass,
) -> Result<WGPURenderPipeline> {
    let ui = matches!(kind, Pass::Overlay | Pass::Hud);
    let shadow = kind == Pass::Depth;
    let post = kind == Pass::Post;
    let blend_alpha = ui || kind == Pass::Effects;
    let attr = |location, offset, format| WGPUVertexAttribute {
        shaderLocation: location,
        offset,
        format,
        ..Default::default()
    };
    let v = [
        attr(0, 0, WGPUVertexFormat_Float32x3),
        attr(1, 12, WGPUVertexFormat_Float32x2),
        attr(2, 20, WGPUVertexFormat_Unorm8x4),
    ];
    let ins: [_; 13] =
        std::array::from_fn(|i| attr(i as u32 + 3, i as u64 * 16, WGPUVertexFormat_Float32x4));
    let plain = [&ins[..6], &ins[11..]].concat();
    let attrs = match kind {
        Pass::Depth => &ins[6..11],
        Pass::Sun => &ins[..],
        _ => &plain[..],
    };
    let buffers = [
        WGPUVertexBufferLayout {
            stepMode: WGPUVertexStepMode_Vertex,
            arrayStride: 24,
            attributes: v.as_ptr(),
            attributeCount: if shadow { 1 } else { 3 },
            ..Default::default()
        },
        WGPUVertexBufferLayout {
            stepMode: WGPUVertexStepMode_Instance,
            arrayStride: std::mem::size_of::<Instance>() as u64,
            attributes: attrs.as_ptr(),
            attributeCount: attrs.len(),
            ..Default::default()
        },
    ];
    let blend = WGPUBlendState {
        color: WGPUBlendComponent {
            srcFactor: WGPUBlendFactor_SrcAlpha,
            dstFactor: WGPUBlendFactor_OneMinusSrcAlpha,
            operation: WGPUBlendOperation_Add,
        },
        alpha: WGPUBlendComponent {
            srcFactor: WGPUBlendFactor_One,
            dstFactor: WGPUBlendFactor_OneMinusSrcAlpha,
            operation: WGPUBlendOperation_Add,
        },
    };
    let target = WGPUColorTargetState {
        format: FORMAT,
        blend: if blend_alpha { &blend } else { null() },
        writeMask: WGPUColorWriteMask_All,
        ..Default::default()
    };
    let entry = WGPUStringView {
        data: null(),
        length: usize::MAX,
    };
    let frag = WGPUFragmentState {
        module: fs,
        entryPoint: entry,
        targetCount: 1,
        targets: &target,
        ..Default::default()
    };
    let depth = WGPUDepthStencilState {
        format: if shadow { LIGHT_DEPTH } else { DEPTH },
        depthBias: if shadow { 2 } else { 0 },
        depthBiasSlopeScale: if shadow { 1.25 } else { 0. },
        depthWriteEnabled: (!blend_alpha) as u32,
        depthCompare: if ui {
            WGPUCompareFunction_Always
        } else {
            WGPUCompareFunction_LessEqual
        },
        ..Default::default()
    };
    let desc = WGPURenderPipelineDescriptor {
        vertex: WGPUVertexState {
            module: vs,
            entryPoint: entry,
            bufferCount: if post { 0 } else { 2 },
            buffers: if post { null() } else { buffers.as_ptr() },
            ..Default::default()
        },
        fragment: if shadow { null() } else { &frag },
        primitive: WGPUPrimitiveState {
            topology: WGPUPrimitiveTopology_TriangleList,
            frontFace: WGPUFrontFace_CCW,
            cullMode: WGPUCullMode_None,
            ..Default::default()
        },
        depthStencil: if post || kind == Pass::Hud {
            null()
        } else {
            &depth
        },
        multisample: WGPUMultisampleState {
            count: 1,
            mask: u32::MAX,
            ..Default::default()
        },
        ..Default::default()
    };
    use std::{
        cell::RefCell,
        ffi::c_void,
        rc::Rc,
        task::{Poll, Waker},
    };
    type Slot = RefCell<(Option<Result<WGPURenderPipeline>>, Option<Waker>)>;
    unsafe extern "C" fn done(
        status: u32,
        p: WGPURenderPipeline,
        _: WGPUStringView,
        ptr: *mut c_void,
        _: *mut c_void,
    ) {
        let slot = Rc::from_raw(ptr as *const Slot);
        let mut state = slot.borrow_mut();
        state.0 = Some(if status == 1 {
            Ok(p)
        } else {
            Err(zeus::Error(status))
        });
        if let Some(w) = state.1.take() {
            w.wake()
        }
    }
    let slot = Rc::new(Slot::default());
    let ptr = Rc::into_raw(slot.clone());
    let future = wgpuDeviceCreateRenderPipelineAsync(
        d,
        &desc,
        WGPUCreateRenderPipelineAsyncCallbackInfo {
            mode: WGPUCallbackMode_AllowProcessEvents,
            callback: Some(done),
            userdata1: ptr as *mut _,
            ..Default::default()
        },
    );
    if future.id == 0 {
        drop(Rc::from_raw(ptr));
        return Err(zeus::Error(WEB_BUSY));
    }
    std::future::poll_fn(|cx| {
        let mut s = slot.borrow_mut();
        if let Some(r) = s.0.take() {
            Poll::Ready(r)
        } else {
            s.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    })
    .await
}
unsafe fn binding(
    d: WGPUDevice,
    p: WGPURenderPipeline,
    v: WGPUTextureView,
    s: WGPUSampler,
    depth: WGPUTextureView,
    cmp: WGPUSampler,
    wide: WGPUTextureView,
) -> WGPUBindGroup {
    let layout = wgpuRenderPipelineGetBindGroupLayout(p, 0);
    let entries = [
        WGPUBindGroupEntry {
            binding: 0,
            textureView: v,
            size: u64::MAX,
            ..Default::default()
        },
        WGPUBindGroupEntry {
            binding: 1,
            sampler: s,
            size: u64::MAX,
            ..Default::default()
        },
        WGPUBindGroupEntry {
            binding: 2,
            textureView: depth,
            size: u64::MAX,
            ..Default::default()
        },
        WGPUBindGroupEntry {
            binding: 3,
            sampler: cmp,
            size: u64::MAX,
            ..Default::default()
        },
        WGPUBindGroupEntry {
            binding: 4,
            textureView: wide,
            size: u64::MAX,
            ..Default::default()
        },
    ];
    let group = wgpuDeviceCreateBindGroup(
        d,
        &WGPUBindGroupDescriptor {
            layout,
            entries: entries.as_ptr(),
            entryCount: if depth.is_null() { 2 } else { 5 },
            ..Default::default()
        },
    );
    wgpuBindGroupLayoutRelease(layout);
    group
}
unsafe fn buffer(d: WGPUDevice, n: usize) -> WGPUBuffer {
    wgpuDeviceCreateBuffer(
        d,
        &WGPUBufferDescriptor {
            size: n as u64,
            usage: WGPUBufferUsage_Vertex | WGPUBufferUsage_CopyDst,
            ..Default::default()
        },
    )
}
unsafe fn upload<T>(q: WGPUQueue, b: WGPUBuffer, data: &[T]) {
    if !data.is_empty() {
        wgpuQueueWriteBuffer(q, b, 0, data.as_ptr().cast(), size_of_val(data));
    }
}
pub struct Renderer {
    screen: Screen,
    depth: WGPUTextureView,
    retro: retro::Retro,
    pipes: [WGPURenderPipeline; 6],
    groups: Vec<WGPUBindGroup>,
    maps: Vec<WGPUTextureView>,
    verts: WGPUBuffer,
    hud: WGPUBuffer,
    instances: WGPUBuffer,
}
impl Renderer {
    pub async fn new(benchmark_nearest: bool) -> Result<Self> {
        unsafe {
            let screen = Screen::new().await?;
            let d = screen.device.raw();
            screen
                .surface
                .configure_async(
                    &screen.device,
                    WGPUSurfaceConfiguration {
                        width: 1280,
                        height: 720,
                        format: FORMAT,
                        usage: WGPUTextureUsage_RenderAttachment,
                        presentMode: WGPUPresentMode_Fifo,
                        ..Default::default()
                    },
                    &[],
                )
                .await?;
            let vs = shader(d, &zeus::fetch("world.vert.spv").await?.to_vec());
            let fs = shader(d, &zeus::fetch("world.frag.spv").await?.to_vec());
            let lit_vs = shader(d, &zeus::fetch("lit.vert.spv").await?.to_vec());
            let lit_fs = shader(d, &zeus::fetch("lit.frag.spv").await?.to_vec());
            let depth_vs = shader(d, &zeus::fetch("shadow.vert.spv").await?.to_vec());
            let wide_vs = shader(d, &zeus::fetch("wide.vert.spv").await?.to_vec());
            let pipes = [
                pipeline(d, vs, fs, Pass::World).await?,
                pipeline(d, vs, fs, Pass::Overlay).await?,
                pipeline(d, lit_vs, lit_fs, Pass::Sun).await?,
                pipeline(d, depth_vs, std::ptr::null_mut(), Pass::Depth).await?,
                pipeline(d, wide_vs, std::ptr::null_mut(), Pass::Depth).await?,
                pipeline(d, vs, fs, Pass::Effects).await?,
            ];
            let mut maps = Vec::new();
            for (w, h) in SHADOW_SIZES.into_iter().chain(FAR_SIZES.map(|w| (w, w))) {
                for _ in 0..2 {
                    let depth = screen.device.texture(
                        w,
                        h,
                        LIGHT_DEPTH,
                        WGPUTextureUsage_RenderAttachment | WGPUTextureUsage_TextureBinding,
                    )?;
                    maps.push(wgpuTextureCreateView(depth.raw(), null()));
                }
            }
            // Linear comparison filtering blends four depth test results. The color
            // atlas continues to use a different sampler with nearest texels.
            let filter = if benchmark_nearest {
                WGPUFilterMode_Nearest
            } else {
                WGPUFilterMode_Linear
            };
            let cmp = wgpuDeviceCreateSampler(
                d,
                &WGPUSamplerDescriptor {
                    addressModeU: WGPUAddressMode_ClampToEdge,
                    addressModeV: WGPUAddressMode_ClampToEdge,
                    addressModeW: WGPUAddressMode_ClampToEdge,
                    magFilter: filter,
                    minFilter: filter,
                    mipmapFilter: WGPUMipmapFilterMode_Nearest,
                    compare: WGPUCompareFunction_LessEqual,
                    maxAnisotropy: 1,
                    ..Default::default()
                },
            );
            let mut groups = Vec::new();
            let mut hud = None;
            for name in ["atlas", "scenery", "interiors", "annual"] {
                let info = zeus::fetch(&format!("{name}.ktx2?info")).await?.to_vec();
                if info.len() < size_of::<TextureInfo>() {
                    return Err(zeus::Error(WEB_INVALID));
                }
                let info = std::ptr::read_unaligned(info.as_ptr().cast::<TextureInfo>());
                let count = info.mipLevelCount.min(7);
                zeus::log(&format!("Atlas {} mips format {}", count, info.format));
                let tex = wgpuDeviceCreateTexture(
                    d,
                    &WGPUTextureDescriptor {
                        size: WGPUExtent3D {
                            width: 2048,
                            height: 2048,
                            depthOrArrayLayers: 1,
                        },
                        format: info.format,
                        dimension: WGPUTextureDimension_2D,
                        usage: WGPUTextureUsage_TextureBinding | WGPUTextureUsage_CopyDst,
                        mipLevelCount: count,
                        sampleCount: 1,
                        ..Default::default()
                    },
                );
                for l in 0..count {
                    let bytes = zeus::fetch(&format!("{name}.ktx2?level={l}"))
                        .await?
                        .to_vec();
                    let side = 2048 >> l;
                    let rows = if info.format >= WGPUTextureFormat_BC1RGBAUnorm {
                        side / 4
                    } else {
                        side
                    };
                    wgpuQueueWriteTexture(
                        screen.queue.raw(),
                        &WGPUTexelCopyTextureInfo {
                            texture: tex,
                            mipLevel: l,
                            aspect: WGPUTextureAspect_All,
                            ..Default::default()
                        },
                        bytes.as_ptr().cast(),
                        bytes.len(),
                        &WGPUTexelCopyBufferLayout {
                            offset: 0,
                            bytesPerRow: bytes.len() as u32 / rows,
                            rowsPerImage: rows,
                        },
                        &WGPUExtent3D {
                            width: side,
                            height: side,
                            depthOrArrayLayers: 1,
                        },
                    );
                }
                let view = wgpuTextureCreateView(tex, null());
                if view.is_null() {
                    return Err(zeus::Error(WEB_REFUSED));
                }

                for i in 0..GROUP_COUNT {
                    let sampler = wgpuDeviceCreateSampler(
                        d,
                        &WGPUSamplerDescriptor {
                            addressModeU: WGPUAddressMode_ClampToEdge,
                            addressModeV: WGPUAddressMode_ClampToEdge,
                            addressModeW: WGPUAddressMode_ClampToEdge,
                            magFilter: WGPUFilterMode_Nearest,
                            minFilter: WGPUFilterMode_Nearest,
                            mipmapFilter: WGPUMipmapFilterMode_Linear,
                            lodMaxClamp: if i == 1 { 0. } else { 5. },
                            maxAnisotropy: 1,
                            ..Default::default()
                        },
                    );
                    let fx = i == EFFECTS;
                    let shadow = if i < 2 || fx {
                        std::ptr::null_mut()
                    } else {
                        maps[(i - 2) % MAPS_PER_CASCADE]
                    };
                    let wide = if i < 2 || fx {
                        std::ptr::null_mut()
                    } else {
                        let k = i - 2;
                        maps[MAPS_PER_CASCADE + 2 * (k / MAPS_PER_CASCADE) + k % 2]
                    };
                    groups.push(binding(
                        d,
                        pipes[if fx { 5 } else { i.min(2) }],
                        view,
                        sampler,
                        shadow,
                        cmp,
                        wide,
                    ));
                    // Same glyphs and mip-zero sampler as native 720p. The
                    // final upscale pass has no depth buffer of its own.
                    if name == "atlas" && i == 1 {
                        let pipe = pipeline(d, vs, fs, Pass::Hud).await?;
                        hud = Some((pipe, binding(d, pipe, view, sampler, shadow, cmp, wide)));
                    }
                    wgpuSamplerRelease(sampler);
                }
                wgpuTextureViewRelease(view);
                wgpuTextureRelease(tex);
            }
            wgpuSamplerRelease(cmp);
            wgpuShaderModuleRelease(lit_vs);
            wgpuShaderModuleRelease(lit_fs);
            wgpuShaderModuleRelease(depth_vs);
            wgpuShaderModuleRelease(wide_vs);
            wgpuShaderModuleRelease(vs);
            wgpuShaderModuleRelease(fs);
            let depth =
                screen
                    .device
                    .texture(1280, 720, DEPTH, WGPUTextureUsage_RenderAttachment)?;
            let depth = wgpuTextureCreateView(depth.raw(), null());
            let retro = retro::Retro::new(&screen, hud.ok_or(zeus::Error(WEB_REFUSED))?).await?;
            let hud = buffer(d, 4 << 20);
            let instances = buffer(d, 1 << 20);
            if depth.is_null()
                || hud.is_null()
                || instances.is_null()
                || maps.iter().any(|p| p.is_null())
                || groups.iter().any(|p| p.is_null())
                || pipes.iter().any(|p| p.is_null())
            {
                return Err(zeus::Error(WEB_REFUSED));
            }
            Ok(Self {
                screen,
                depth,
                retro,
                pipes,
                groups,
                maps,
                verts: std::ptr::null_mut(),
                hud,
                instances,
            })
        }
    }
    pub fn geometry(&mut self, v: &[Vertex]) -> Result<()> {
        unsafe {
            let next = buffer(self.screen.device.raw(), size_of_val(v));
            if next.is_null() {
                return Err(zeus::Error(WEB_REFUSED));
            }
            if !self.verts.is_null() {
                wgpuBufferRelease(self.verts);
            }
            self.verts = next;
            upload(self.screen.queue.raw(), self.verts, v);
            Ok(())
        }
    }
    pub fn submit(&self, b: &Batch) {
        let super_retro = b.upscale_after.is_some();
        let (scene, hud) = b.draws.split_at(b.upscale_after.unwrap_or(b.draws.len()));
        unsafe {
            let q = self.screen.queue.raw();
            upload(q, self.hud, &b.ui);
            upload(q, self.instances, &b.transforms);
            let mut target = WGPUSurfaceTexture::default();
            wgpuSurfaceGetCurrentTexture(self.screen.surface.raw(), &mut target);
            if target.texture.is_null() {
                return;
            }
            let view = wgpuTextureCreateView(target.texture, null());
            let enc = wgpuDeviceCreateCommandEncoder(self.screen.device.raw(), null());
            for (i, &map) in self.maps.iter().enumerate() {
                let wide = i >= MAPS_PER_CASCADE;
                if wide && (b.far_level == 0 || (i - MAPS_PER_CASCADE) / 2 != b.far_level - 1) {
                    continue;
                }
                let casts = |d: &Draw| {
                    if wide {
                        d.cast & FAR != 0 && d.map.is_some_and(|m| m % 2 == i % 2)
                    } else {
                        d.cast & NEAR != 0 && d.map == Some(i)
                    }
                };
                if !scene.iter().any(casts) {
                    continue;
                }
                let depth = WGPURenderPassDepthStencilAttachment {
                    view: map,
                    depthLoadOp: WGPULoadOp_Clear,
                    depthStoreOp: WGPUStoreOp_Store,
                    depthClearValue: 1.,
                    stencilReadOnly: 1,
                    ..Default::default()
                };
                let pass = wgpuCommandEncoderBeginRenderPass(
                    enc,
                    &WGPURenderPassDescriptor {
                        depthStencilAttachment: &depth,
                        ..Default::default()
                    },
                );
                wgpuRenderPassEncoderSetPipeline(pass, self.pipes[3 + wide as usize]);
                wgpuRenderPassEncoderSetVertexBuffer(pass, 0, self.verts, 0, u64::MAX);
                wgpuRenderPassEncoderSetVertexBuffer(pass, 1, self.instances, 0, u64::MAX);
                for draw in scene.iter().filter(|d| casts(d)) {
                    wgpuRenderPassEncoderDraw(
                        pass,
                        draw.depth.count,
                        draw.n,
                        draw.depth.start,
                        draw.first,
                    );
                }
                wgpuRenderPassEncoderEnd(pass);
                wgpuRenderPassEncoderRelease(pass);
            }
            // Shadow passes stay at the selected map sizes. Only the main
            // color/depth buffers and their viewports change resolution.
            let color = WGPURenderPassColorAttachment {
                view: if super_retro { self.retro.scene } else { view },
                depthSlice: u32::MAX,
                loadOp: WGPULoadOp_Clear,
                storeOp: WGPUStoreOp_Store,
                clearValue: WGPUColor {
                    r: 0.04,
                    g: 0.06,
                    b: 0.10,
                    a: 1.,
                },
                ..Default::default()
            };
            let depth = WGPURenderPassDepthStencilAttachment {
                view: if super_retro {
                    self.retro.depth
                } else {
                    self.depth
                },
                depthLoadOp: WGPULoadOp_Clear,
                depthStoreOp: WGPUStoreOp_Discard,
                depthClearValue: 1.,
                stencilReadOnly: 1,
                ..Default::default()
            };
            let desc = WGPURenderPassDescriptor {
                colorAttachments: &color,
                colorAttachmentCount: 1,
                depthStencilAttachment: &depth,
                ..Default::default()
            };
            let pass = wgpuCommandEncoderBeginRenderPass(enc, &desc);
            let mut prev = (usize::MAX, usize::MAX);
            let mut rect = ([0; 4], false, false);
            wgpuRenderPassEncoderSetVertexBuffer(pass, 1, self.instances, 0, u64::MAX);
            for draw in scene {
                if draw.hidden {
                    continue;
                }
                let i = draw
                    .map
                    .map(|i| i + 2 + MAPS_PER_CASCADE * b.far_level.saturating_sub(1))
                    .unwrap_or(draw.ui as usize);
                // Effects reuse the overlay texture but need their own pipeline layout.
                let pipe = if draw.style.fx { 5 } else { i.min(2) };
                let slot = if draw.style.fx { EFFECTS } else { i };
                let group = slot + draw.style.sheet as usize * GROUP_COUNT;
                if (pipe, group) != prev {
                    prev = (pipe, group);
                    wgpuRenderPassEncoderSetPipeline(pass, self.pipes[pipe]);
                    wgpuRenderPassEncoderSetBindGroup(pass, 0, self.groups[group], 0, null());
                    wgpuRenderPassEncoderSetVertexBuffer(
                        pass,
                        0,
                        if draw.ui { self.hud } else { self.verts },
                        0,
                        u64::MAX,
                    );
                }
                let area = (draw.view, draw.mirror, draw.style.cabin);
                if rect != area {
                    rect = area;
                    let [x, y, w, h] = if super_retro {
                        retro::viewport(draw.view)
                    } else {
                        draw.view
                    };
                    let (near, far) = if draw.style.cabin {
                        (0., 0.1)
                    } else if draw.mirror {
                        (0.11, 0.32)
                    } else {
                        (0.33, 1.)
                    };
                    wgpuRenderPassEncoderSetViewport(
                        pass, x as f32, y as f32, w as f32, h as f32, near, far,
                    );
                    wgpuRenderPassEncoderSetScissorRect(pass, x, y, w, h);
                }
                wgpuRenderPassEncoderDraw(
                    pass,
                    draw.range.count,
                    draw.n,
                    draw.range.start,
                    draw.first,
                );
            }
            wgpuRenderPassEncoderEnd(pass);
            wgpuRenderPassEncoderRelease(pass);
            if super_retro {
                self.retro
                    .present(enc, view, b.split, hud, self.hud, self.instances);
            }
            let cmd = wgpuCommandEncoderFinish(enc, null());
            wgpuQueueSubmit(q, 1, &cmd);
            wgpuCommandBufferRelease(cmd);
            wgpuCommandEncoderRelease(enc);
            wgpuSurfacePresent(self.screen.surface.raw());
            wgpuTextureViewRelease(view);
            wgpuTextureRelease(target.texture);
        }
    }
}
