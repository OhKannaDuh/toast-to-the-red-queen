use bevy::{
    asset::RenderAssetUsages,
    ecs::component::Component,
    image::{Image, ImageSampler},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use qrcode::{Color as QrColor, QrCode};

use crate::app::menu::create_lobby::LobbyDraft;

const FALLBACK_BASE_URL: &str = "http://192.16801";

#[derive(Component)]
pub struct QrOverlay;

pub fn current_base_url() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(href) = window.location().href() {
                return href.split('?').next().unwrap_or(&href).to_owned();
            }
        }
    }
    FALLBACK_BASE_URL.to_owned()
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn build_join_url(draft: &LobbyDraft) -> String {
    let base = current_base_url();
    let encoded_names: Vec<String> = draft
        .players
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let trimmed = n.trim();
            let clean = if trimmed.is_empty() {
                format!("Player {}", i + 1)
            } else {
                trimmed.replace(',', "")
            };
            percent_encode(&clean)
        })
        .collect();

    format!(
        "{base}?room={}&names={}&round={}",
        percent_encode(&draft.room_code),
        encoded_names.join(","),
        draft.starting_round
    )
}

pub fn build_qr_image(payload: &str, scale: usize) -> Image {
    let code = QrCode::new(payload.as_bytes()).expect("valid QR payload");
    let modules = code.width();
    let quiet = 4;
    let total_modules = modules + quiet * 2;
    let px = (total_modules * scale) as u32;

    // Carbon ink (#141414) on newsprint (#F2EBD9) for fast camera lock in dim lighting
    let dark: [u8; 4] = [0x14, 0x14, 0x14, 0xFF];
    let light: [u8; 4] = [0xF2, 0xEB, 0xD9, 0xFF];
    let mut pixels = vec![0u8; (px * px * 4) as usize];

    for y in 0..px {
        let my = (y as usize) / scale;
        for x in 0..px {
            let mx = (x as usize) / scale;
            let is_dark = mx >= quiet
                && my >= quiet
                && mx < quiet + modules
                && my < quiet + modules
                && code[(mx - quiet, my - quiet)] == QrColor::Dark;

            let offset = ((y * px + x) * 4) as usize;
            pixels[offset..offset + 4].copy_from_slice(if is_dark { &dark } else { &light });
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: px,
            height: px,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}
