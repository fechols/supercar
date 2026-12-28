//! Super Retro keeps the Zeus surface at 720p. Filter once per source pixel
//! into a second 360p image, then double that image with nearest sampling.
use super::*;

pub(super) struct Retro {
    pub scene: WGPUTextureView,
    pub depth: WGPUTextureView,
    filtered: WGPUTextureView,
    fxaa: Blit,
    double: Blit,
    hud_pipe: WGPURenderPipeline,
    hud_group: WGPUBindGroup,
}

// Round both edges consistently for odd coordinates (notably the mirror).
pub(super) fn viewport([x, y, w, h]: [u32; 4]) -> [u32; 4] {
    [x / 2, y / 2, (x + w) / 2 - x / 2, (y + h) / 2 - y / 2]
}

struct Blit {
    pipe: WGPURenderPipeline,
    group: WGPUBindGroup,
}

impl Blit {
    async unsafe fn new(
        d: WGPUDevice,
        vertex: WGPUShaderModule,
        file: &str,
        input: WGPUTextureView,
        filter: WGPUFilterMode,
    ) -> Result<Self> {
        let fragment = shader(d, &zeus::fetch(file).await?.to_vec());
        let pipe = pipeline(d, vertex, fragment, Pass::Post).await?;
        wgpuShaderModuleRelease(fragment);
        let sampler = wgpuDeviceCreateSampler(
            d,
            &WGPUSamplerDescriptor {
                addressModeU: WGPUAddressMode_ClampToEdge,
                addressModeV: WGPUAddressMode_ClampToEdge,
                addressModeW: WGPUAddressMode_ClampToEdge,
                minFilter: filter,
                magFilter: filter,
                mipmapFilter: WGPUMipmapFilterMode_Nearest,
                maxAnisotropy: 1,
                ..Default::default()
            },
        );
        let none = std::ptr::null_mut();
        let group = binding(d, pipe, input, sampler, none, std::ptr::null_mut(), none);
        wgpuSamplerRelease(sampler);
        Ok(Self { pipe, group })
    }

    unsafe fn draw(
        &self,
        enc: WGPUCommandEncoder,
        view: WGPUTextureView,
        split: bool,
        overlay: impl FnOnce(WGPURenderPassEncoder),
    ) {
        let color = WGPURenderPassColorAttachment {
            view,
            depthSlice: u32::MAX,
            loadOp: WGPULoadOp_Clear,
            storeOp: WGPUStoreOp_Store,
            ..Default::default()
        };
        let pass = wgpuCommandEncoderBeginRenderPass(
            enc,
            &WGPURenderPassDescriptor {
                colorAttachments: &color,
                colorAttachmentCount: 1,
                ..Default::default()
            },
        );
        wgpuRenderPassEncoderSetPipeline(pass, self.pipe);
        wgpuRenderPassEncoderSetBindGroup(pass, 0, self.group, 0, null());
        wgpuRenderPassEncoderDraw(pass, 3, 1, 0, split as u32);
        overlay(pass);
        wgpuRenderPassEncoderEnd(pass);
        wgpuRenderPassEncoderRelease(pass);
    }
}

impl Retro {
    pub(super) async unsafe fn new(
        screen: &Screen,
        (hud_pipe, hud_group): (WGPURenderPipeline, WGPUBindGroup),
    ) -> Result<Self> {
        let d = screen.device.raw();
        let [_, _, w, h] = viewport(FULL);
        let target = |format, flags| -> Result<WGPUTextureView> {
            let texture =
                screen
                    .device
                    .texture(w, h, format, WGPUTextureUsage_RenderAttachment | flags)?;
            Ok(wgpuTextureCreateView(texture.raw(), null()))
        };
        let scene = target(FORMAT, WGPUTextureUsage_TextureBinding)?;
        let depth = target(DEPTH, 0)?;
        let filtered = target(FORMAT, WGPUTextureUsage_TextureBinding)?;
        let vertex = shader(d, &zeus::fetch("post.vert.spv").await?.to_vec());
        let fxaa = Blit::new(d, vertex, "fxaa.frag.spv", scene, WGPUFilterMode_Linear).await?;
        let double = Blit::new(
            d,
            vertex,
            "nearest.frag.spv",
            filtered,
            WGPUFilterMode_Nearest,
        )
        .await?;
        wgpuShaderModuleRelease(vertex);
        Ok(Self {
            scene,
            depth,
            filtered,
            fxaa,
            double,
            hud_pipe,
            hud_group,
        })
    }

    pub(super) unsafe fn present(
        &self,
        enc: WGPUCommandEncoder,
        view: WGPUTextureView,
        split: bool,
        hud: &[Draw],
        vertices: WGPUBuffer,
        instances: WGPUBuffer,
    ) {
        self.fxaa.draw(enc, self.filtered, split, |_| {});
        // Composite directly over the doubled world in the same 720p pass.
        // This avoids storing and loading a second full-resolution picture.
        self.double.draw(enc, view, false, |pass| {
            if hud.is_empty() {
                return;
            }
            wgpuRenderPassEncoderSetPipeline(pass, self.hud_pipe);
            wgpuRenderPassEncoderSetBindGroup(pass, 0, self.hud_group, 0, null());
            wgpuRenderPassEncoderSetVertexBuffer(pass, 0, vertices, 0, u64::MAX);
            wgpuRenderPassEncoderSetVertexBuffer(pass, 1, instances, 0, u64::MAX);
            for draw in hud {
                debug_assert!(
                    draw.ui
                        && !draw.style.fx
                        && draw.style.sheet == PageTexture::Base
                        && draw.view == FULL
                );
                wgpuRenderPassEncoderDraw(
                    pass,
                    draw.range.count,
                    draw.n,
                    draw.range.start,
                    draw.first,
                );
            }
        });
    }
}
