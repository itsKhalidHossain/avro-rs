pub mod transliterate;

use transliterate::transliterate;

/// Parses the input string by translating it from Latin script to Bengali script.
/// # Arguments
/// * `input` - The input string in Latin script to be parsed and translated.
/// # Returns
/// A `String` representing the translated Bengali script.
/// Example:
/// ```
/// use avro_rs::parse;
/// let result = parse("ami banglar gan gai");
/// assert_eq!(result, "আমি বাংলার গান গাই");
/// ```
pub fn parse<S: AsRef<str>>(input: S) -> String {
    let mut result = String::new();
    let chars: Vec<char> = input
        .as_ref()
        .chars()
        .map(|c| match c {
            'A' | 'E' | 'B' | 'C' | 'F' | 'H' | 'K' | 'L' | 'M' | 'P' | 'Q' | 'V' | 'W' | 'X' => {
                c.to_ascii_lowercase() // Normalize certain uppercase letters to lowercase.
            }
            _ => c,
        })
        .collect();

    let mut idx = 0;
    while idx < chars.len() {
        // If the current character is non-ASCII (emoji, existing Bengali, etc.),
        // append it unchanged and move on.
        if !chars[idx].is_ascii() {
            result.push(chars[idx]);
            idx += 1;
            continue;
        }
        
        let mut found = false;

        // Try longer segments first (up to 5 characters)
        for take in (1..=5).rev() {
            if idx + take > chars.len() {
                continue; // Not enough characters left
            }

            let segment: String = chars[idx..idx + take].iter().copied().collect();

            // Compute prefix and suffix characters (if present)
            let prefix = if idx > 0 { Some(chars[idx - 1]) } else { None };
            let suffix = chars.get(idx + take).copied();

            if let Some(output) = transliterate(&segment, prefix, suffix) {
                result.push_str(output);
                idx += take;
                found = true;
                break;
            }
        }

        if !found {
            // Didn't match. Push the single current character as-is.
            result.push(chars[idx]);
            idx += 1;
        }
    }

    result
}
