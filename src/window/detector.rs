use uiautomation::{UIElement, UITreeWalker};

pub fn detect_discord_window(root: &UIElement, walker: &UITreeWalker) -> Option<UIElement> {
    let windows: Vec<UIElement> = get_windows(&root, &walker);
    for window in windows {
        let name = window.get_name().unwrap_or_default();
        let class = window.get_classname().unwrap_or_default();
        if class != "Chrome_WidgetWin_1" || !name.ends_with("Discord"){
            continue;
        }
        return Some(window);
    }
    None
}

fn get_windows(root: &UIElement, walker: &UITreeWalker) -> Vec<UIElement> {
    let mut windows: Vec<UIElement> = Vec::new();
    let mut current_control = walker.get_first_child(&root);
    while let Ok(element) = current_control {
        current_control = walker.get_next_sibling(&element);
        windows.push(element);
    }
    windows
}