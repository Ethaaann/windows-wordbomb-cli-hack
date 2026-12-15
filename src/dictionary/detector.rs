pub fn find_longest_word<'a>(dictionary: &[&'a str], letters: &str, ) -> Option<&'a str> {
    let letters = letters.to_lowercase();
    dictionary.iter().copied().filter(|word| word.starts_with(&letters)).max_by_key(|word| word.chars().count())
}