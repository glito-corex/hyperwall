// Informations de data/info.inf, intégrées au programme à la compilation.
const INFO: &str = include_str!("../../data/info.inf");

/// Lit une ligne du type `clé: { valeur };`
pub fn info(key: &str) -> &'static str {
    INFO.lines()
        .find_map(|l| l.trim().strip_prefix(key)?.trim_start().strip_prefix(':'))
        .map(|v| v.trim().trim_end_matches(';').trim().trim_matches(['{', '}']).trim())
        .unwrap_or("")
}
