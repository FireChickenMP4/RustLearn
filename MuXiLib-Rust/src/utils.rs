const DEFUALT_SQL_SAFE_KEYWORD_LEN: usize = 32;
pub fn sql_safe_like_keyword(input: String) -> String {
    let mut result: String = input.chars().take(DEFUALT_SQL_SAFE_KEYWORD_LEN).collect();

    result = result.replace('%', "\\%").replace('_', "\\_");

    if result == "%" || result == "_" || result.is_empty() {
        String::new()
    } else {
        result
    }
}
