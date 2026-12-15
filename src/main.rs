mod discord;
mod window;
mod dictionary;

use std::thread;
use std::time::Duration;
use uiautomation::UIAutomation;

use dictionary::{
    load_dictionary,
    find_longest_word,
};
use discord::{
    find_wordbomb_tree_from_window,
    get_wordbomb_user_state,
    get_wordbomb_letters,
    UserState,
};
use window::detect_discord_window;

fn main() {
    let automation = UIAutomation::new().unwrap();
    let root = automation.get_root_element().unwrap();
    let walker = automation.get_raw_view_walker().unwrap();

    let Some(discord) = detect_discord_window(&root, &walker) else {
        println!("Discord not detected");
        return;
    };

    if find_wordbomb_tree_from_window(&discord, &walker, 0).is_none() {
        println!("Word Bomb not detected");
        return;
    }

    println!("Word Bomb detected");
    let engine = match discord::load_ocr_engine() {
        Ok(engine) => {
            println!("OCR engine loaded");
            engine
        }
        Err(error) => {
            println!("OCR initialization failed: {}", error);
            return;
        }
    };

    println!("To ensure a reliable result, you must split your screen between Discord and the terminal; your Discord window must always remain on your screen.");
    let dictionary: Vec<&'static str> = load_dictionary();
    let username = "my_username"; // Username.
    let mut letters_captured = false;
    loop {
        let wordbomb = find_wordbomb_tree_from_window(&discord, &walker, 0);
        let current_state = wordbomb.as_ref().and_then(|root| {
            get_wordbomb_user_state(root, &walker, username)
        });

        match current_state.as_ref() {
            Some(UserState::Playing) if !letters_captured => {
                if let Some(root) = wordbomb.as_ref() {
                    match get_wordbomb_letters(root, &walker, &engine) {
                        Ok(letters) => {
                            match find_longest_word(&dictionary, &letters) {
                                Some(word) => println!("{} -> {}", letters, word),
                                None => println!("No word found"),
                            }
                            letters_captured = true;
                        }
                        Err(error) => {
                            println!("{}", error);
                        }
                    }
                }
            }

            Some(UserState::InMenu | UserState::Spectating | UserState::InGame) => {
                letters_captured = false;
            }
            _ => {}
        }

        thread::sleep(Duration::from_millis(500));
    }
}