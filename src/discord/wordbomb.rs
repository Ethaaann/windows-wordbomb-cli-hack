use uiautomation::{UIElement, UITreeWalker};
use ocrs::{ImageSource, OcrEngine};
use std::error::Error;
use crate::discord::find_wordbomb_element;

#[derive(Debug, PartialEq, Eq)]
pub enum UserState {
    InMenu,
    Spectating,
    InGame,
    Playing
}

pub fn get_wordbomb_user_state(root: &UIElement, walker: &UITreeWalker, username: &str) -> Option<UserState> {
    if !is_original_mode(root, walker) {
        return Some(UserState::InMenu);
    }

    let element = find_wordbomb_element(root, walker,
        &|element| {
            let class = element.get_classname().unwrap_or_default();
            let id = element.get_automation_id().unwrap_or_default();
            id == "a-list-canvas" || id == "spectator-btn" || class.split_whitespace().any(|c| { matches!(c, "spectate-game-join" | "nav-leave-surrender")})
        },
        0,
    )?;

    let class = element.get_classname().ok()?;
    let id = element.get_automation_id().ok()?;
    if id == "spectator-btn" || class.split_whitespace().any(|c| c == "spectate-game-join") {
        return Some(UserState::Spectating);
    }

    if id == "a-list-canvas" || class.split_whitespace().any(|c| c == "nav-leave-surrender") {
        let current_player = get_current_player(root, walker)?;
        if current_player == username {
            return Some(UserState::Playing);
        }
        return Some(UserState::InGame);
    }
    None
}

pub fn is_original_mode(root: &UIElement, walker: &UITreeWalker) -> bool {
    let players = find_wordbomb_element(root, walker,
        &|element| {
            element.get_automation_id().unwrap_or_default()
                == "player-container"
        },
        0,
    );
    let letters = find_wordbomb_element(root, walker,
        &|element| {
            element.get_classname()
                .unwrap_or_default()
                .split_whitespace()
                .any(|c| c == "wb-letter-container")
        },
        0,
    );
    players.is_some() && letters.is_some()
}

fn get_current_player(root: &UIElement, walker: &UITreeWalker) -> Option<String> {
    let player = find_wordbomb_element(root, walker,
        &|element| {
            element.get_classname()
                .unwrap_or_default()
                .split_whitespace()
                .any(|c| c == "po-turn")
        },
        0,
    )?;
    let name_container = find_wordbomb_element(&player, walker,
        &|element| {
            element.get_classname().unwrap_or_default() == "po-name"
        },
        0,
    )?;
    let name_element = find_wordbomb_element(&name_container, walker,
        &|element| {
            !element.get_name().unwrap_or_default().trim().is_empty()
        },
        0,
    )?;

    name_element.get_name().ok()
}

// Calculations and resizing carried out using artificial intelligence
pub fn capture_wordbomb_letters(root: &UIElement, walker: &UITreeWalker, ) -> Result<image::RgbaImage, Box<dyn Error>> {
    use xcap::Monitor;
    let container = find_wordbomb_element(root, walker,
        &|element| {
            element.get_classname().unwrap_or_default() == "wb-letter-container"
        },
        0,
    ).ok_or("Letter container not found")?;

    let rect = container.get_bounding_rectangle()?;
    let left = rect.get_left();
    let top = rect.get_top();
    let width = u32::try_from(rect.get_right() - left)?;
    let height = u32::try_from(rect.get_bottom() - top)?;
    let monitor = Monitor::from_point(left, top)?;
    let x = u32::try_from(left - monitor.x()?)?;
    let y = u32::try_from(top - monitor.y()?)?;
    let image = monitor.capture_region(x, y, width, height)?;
    let (width, height) = image.dimensions();
    let cropped = image::imageops::crop_imm(&image,
        (width as f32 * 0.40) as u32,
        (height as f32 * 0.09) as u32,
        (width as f32 * 0.20) as u32,
        (height as f32 * 0.11) as u32,
    ).to_image();
    Ok(cropped)
}

// Calculations and resizing carried out using artificial intelligence
pub fn get_wordbomb_letters(root: &UIElement, walker: &UITreeWalker, engine: &OcrEngine, ) -> Result<String, Box<dyn Error>> {
    let captured = capture_wordbomb_letters(root, walker)?;
    let grayscale = image::DynamicImage::ImageRgba8(captured).to_luma8();
    let (width, height) = grayscale.dimensions();
    let mut cropped = image::imageops::crop_imm(&grayscale, 0, 0, width, (height as f32 * 0.70).ceil() as u32).to_image();
    for pixel in cropped.pixels_mut() {
        pixel.0[0] = if pixel.0[0] > 170 {
            0
        } else {
            255
        };
    }

    let processed = image::imageops::resize(&cropped, cropped.width() * 3, cropped.height() * 3, image::imageops::FilterType::Nearest, );
    let rgb = image::DynamicImage::ImageLuma8(processed).to_rgb8();
    let source = ImageSource::from_bytes(
        rgb.as_raw(),
        rgb.dimensions(),
    )?;

    let input = engine.prepare_input(source)?;
    let text = engine.get_text(&input)?;
    let letters: String = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    if letters.is_empty()
        || !letters.chars().all(|c| c.is_ascii_uppercase())
    {
        return Err(format!("Invalid OCR result: {:?}", text).into());
    }

    Ok(letters)
}