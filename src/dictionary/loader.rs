pub fn load_dictionary() -> Vec<&'static str> {
    include_str!("../data/words.txt").lines().map(str::trim).filter(|word| !word.is_empty()).collect()
}