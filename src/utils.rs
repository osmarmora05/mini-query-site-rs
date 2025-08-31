pub fn replace_spaces_with_plus(word: String) -> String {
    let aux = format!("+{}", word.trim());
    aux.replace(" ", "+")
}
