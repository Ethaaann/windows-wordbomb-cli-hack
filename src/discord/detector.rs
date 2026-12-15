use uiautomation::{UIElement, UITreeWalker};

pub fn find_wordbomb_tree_from_window(window: &UIElement, walker: &UITreeWalker, depth: usize) -> Option<UIElement> {
    if depth >= 100{
        return None;
    }
    let name = window.get_name().unwrap_or_default();
    let id = window.get_automation_id().unwrap_or_default();
    if id == "RootWebArea" && (name == "Word Bomb" || name.starts_with("Word Bomb.")) {
        return Some(window.clone());
    }
    let mut first_child = walker.get_first_child(window);
    while let Ok(child) = first_child {
        if let Some(found) = find_wordbomb_tree_from_window(&child, walker, depth + 1){
            return Some(found);
        }
        first_child = walker.get_next_sibling(&child);
    }
    None
}

pub fn find_wordbomb_element(element: &UIElement, walker: &UITreeWalker, predicate: &impl Fn(&UIElement) -> bool, depth: usize) -> Option<UIElement> {
    if depth >= 100{
        return None;
    }
    if predicate(element) {
        return Some(element.clone());
    }

    let mut first_child = walker.get_first_child(element);
    while let Ok(child) = first_child {
        if let Some(found) = find_wordbomb_element(&child, walker, predicate, depth + 1){
            return Some(found);
        }
        first_child = walker.get_next_sibling(&child);
    }
    None
}