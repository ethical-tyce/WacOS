//! Local Lumen query routing, app ranking and instant answers.
//! This module has no platform dependencies; search text is never executed.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    All,
    Apps,
    Files,
    Content,
    Settings,
    Web,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Query<'a> {
    pub scope: Scope,
    pub text: &'a str,
}

impl<'a> Query<'a> {
    pub fn allows_files(&self) -> bool {
        matches!(self.scope, Scope::All | Scope::Files | Scope::Content)
    }

    pub fn allows_web(&self) -> bool {
        matches!(self.scope, Scope::All | Scope::Web)
    }

    /// A scope requires whitespace or a colon after its command word. Bare
    /// names such as `settings` stay searchable as installed applications.
    pub fn parse(input: &'a str) -> Self {
        let input = input.trim_start();
        let Some(end) = input.find(|c: char| c.is_whitespace() || c == ':') else {
            return Self {
                scope: Scope::All,
                text: input.trim_end(),
            };
        };
        let prefix = input[..end].to_ascii_lowercase();
        let scope = match prefix.as_str() {
            "app" | "apps" => Scope::Apps,
            "file" | "files" => Scope::Files,
            "content" => Scope::Content,
            "setting" | "settings" => Scope::Settings,
            "web" => Scope::Web,
            _ => {
                return Self {
                    scope: Scope::All,
                    text: input.trim_end(),
                }
            }
        };
        Self {
            scope,
            text: input[end..].trim_start_matches(':').trim(),
        }
    }
}

fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .chars()
        .filter_map(|c| {
            Some(match c {
                'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' => 'i',
                'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
                'ú' | 'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                'ñ' => 'n',
                // Accept decomposed Latin accents as well as precomposed names.
                '\u{0300}'..='\u{036f}' => return None,
                _ => c,
            })
        })
        .collect()
}

/// Rank app names and caller-supplied aliases. Exact names outrank prefixes,
/// then word prefixes, multiword matches, abbreviations and substrings.
/// Scores use the shell's existing 0..=120 scale, leaving usage boosts comparable.
pub fn score(name: &str, query: &str, aliases: &[&str]) -> u32 {
    let query = normalized(query);
    if query.is_empty() || query.len() > 512 {
        return 0;
    }
    let name = normalized(name);
    let rank = |name: &str| {
        if name == query {
            return 120;
        }
        if name.starts_with(&query) {
            return 100;
        }
        let words: Vec<_> = name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        if words.iter().any(|word| word.starts_with(&query)) {
            return 80;
        }
        let terms: Vec<_> = query.split_whitespace().collect();
        if terms.len() > 1
            && terms
                .iter()
                .all(|term| words.iter().any(|w| w.starts_with(term)))
        {
            return 75;
        }
        let acronym: String = words
            .iter()
            .filter_map(|word| word.chars().next())
            .collect();
        if query.chars().count() > 1 && acronym.starts_with(&query) {
            return 70;
        }
        if name.contains(&query) {
            return 50;
        }
        // Subsequence matching tolerates omitted characters, while bounding
        // the query and requiring at least three letters to avoid noisy hits.
        if query.chars().count() >= 3 && !query.contains(' ') {
            let mut wanted = query.chars();
            let mut next = wanted.next();
            for c in name.chars() {
                if next == Some(c) {
                    next = wanted.next();
                }
            }
            if next.is_none() {
                return 25;
            }
        }
        0
    };
    aliases
        .iter()
        .map(|alias| {
            let alias = normalized(alias);
            if alias == query {
                95
            } else {
                rank(&alias).min(60)
            }
        })
        .fold(rank(&name), u32::max)
}

#[derive(Clone, Copy, PartialEq)]
enum Dimension {
    Length,
    Mass,
    Volume,
    Duration,
    Temperature,
}

fn unit(name: &str) -> Option<(Dimension, f64, f64)> {
    use Dimension::*;
    let (dimension, factor, offset) = match name {
        "m" | "metre" | "metres" | "meter" | "meters" => (Length, 1.0, 0.0),
        "cm" | "centimetre" | "centimetres" | "centimeter" | "centimeters" => (Length, 0.01, 0.0),
        "mm" | "millimetre" | "millimetres" | "millimeter" | "millimeters" => (Length, 0.001, 0.0),
        "km" | "kilometre" | "kilometres" | "kilometer" | "kilometers" => (Length, 1000.0, 0.0),
        "in" | "inch" | "inches" => (Length, 0.0254, 0.0),
        "ft" | "foot" | "feet" => (Length, 0.3048, 0.0),
        "yd" | "yard" | "yards" => (Length, 0.9144, 0.0),
        "mi" | "mile" | "miles" => (Length, 1609.344, 0.0),
        "kg" | "kilogram" | "kilograms" => (Mass, 1.0, 0.0),
        "g" | "gram" | "grams" => (Mass, 0.001, 0.0),
        "mg" | "milligram" | "milligrams" => (Mass, 0.000001, 0.0),
        "lb" | "lbs" | "pound" | "pounds" => (Mass, 0.45359237, 0.0),
        "oz" | "ounce" | "ounces" => (Mass, 0.028349523125, 0.0),
        "l" | "litre" | "litres" | "liter" | "liters" => (Volume, 1.0, 0.0),
        "ml" | "millilitre" | "millilitres" | "milliliter" | "milliliters" => (Volume, 0.001, 0.0),
        "s" | "sec" | "second" | "seconds" => (Duration, 1.0, 0.0),
        "min" | "minute" | "minutes" => (Duration, 60.0, 0.0),
        "h" | "hr" | "hour" | "hours" => (Duration, 3600.0, 0.0),
        "d" | "day" | "days" => (Duration, 86400.0, 0.0),
        "c" | "°c" | "celsius" => (Temperature, 1.0, 0.0),
        "f" | "°f" | "fahrenheit" => (Temperature, 5.0 / 9.0, -32.0 * 5.0 / 9.0),
        "k" | "kelvin" => (Temperature, 1.0, -273.15),
        _ => return None,
    };
    Some((dimension, factor, offset))
}

fn format_number(value: f64) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    if value == 0.0 {
        return Some("0".into());
    }
    // Twelve significant digits, retaining tiny/large answers with scientific notation.
    let magnitude = value.abs().log10().floor() as i32;
    if !(-6..12).contains(&magnitude) {
        return Some(format!("{:.11e}", value));
    }
    let decimals = (11 - magnitude).max(0) as usize;
    let value = format!("{:.*}", decimals, value);
    Some(if value.contains('.') {
        value
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        value
    })
}

fn conversion(input: &str) -> Option<String> {
    let lower = input.to_lowercase();
    let parts: Vec<_> = lower.split_whitespace().collect();
    let (quantity, to) = match parts.as_slice() {
        [quantity, "in" | "to", to] => ((*quantity).to_string(), *to),
        [number, from, "in" | "to", to] => (format!("{number}{from}"), *to),
        _ => return None,
    };
    let boundary = quantity
        .char_indices()
        .find(|(_, c)| c.is_alphabetic() && *c != 'e' || *c == '°')?
        .0;
    let value = quantity[..boundary].replace(',', ".").parse::<f64>().ok()?;
    if !value.is_finite() {
        return None;
    }
    let (from_dimension, from_factor, from_offset) = unit(&quantity[boundary..])?;
    let (to_dimension, to_factor, to_offset) = unit(to)?;
    if from_dimension != to_dimension {
        return None;
    }
    let base = value * from_factor + from_offset;
    if from_dimension == Dimension::Temperature && base < -273.150000001 {
        return None;
    }
    Some(format!(
        "{} {}",
        format_number((base - to_offset) / to_factor)?,
        to
    ))
}

struct Arithmetic<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: usize,
}
impl Arithmetic<'_> {
    fn take(&mut self, token: u8) -> bool {
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
        if self.bytes.get(self.at) == Some(&token) {
            self.at += 1;
            true
        } else {
            false
        }
    }
    fn sum(&mut self) -> Option<f64> {
        let mut n = self.product()?;
        loop {
            if self.take(b'+') {
                n += self.product()?;
            } else if self.take(b'-') {
                n -= self.product()?;
            } else {
                return Some(n);
            }
            if !n.is_finite() {
                return None;
            }
        }
    }
    fn product(&mut self) -> Option<f64> {
        let mut n = self.unary()?;
        loop {
            if self.take(b'*') {
                n *= self.unary()?;
            } else if self.take(b'/') {
                n /= self.unary()?;
            } else {
                return Some(n);
            }
            if !n.is_finite() {
                return None;
            }
        }
    }
    fn unary(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > 64 {
            return None;
        }
        let answer = if self.take(b'+') {
            self.unary()
        } else if self.take(b'-') {
            self.unary().map(|n| -n)
        } else {
            self.power()
        };
        self.depth -= 1;
        answer
    }
    fn power(&mut self) -> Option<f64> {
        let n = self.primary()?;
        if self.take(b'^') {
            let value = n.powf(self.unary()?);
            value.is_finite().then_some(value)
        } else {
            Some(n)
        }
    }
    fn primary(&mut self) -> Option<f64> {
        let mut n = if self.take(b'(') {
            let value = self.sum()?;
            if !self.take(b')') {
                return None;
            }
            value
        } else {
            // take() above consumes leading whitespace without accepting it within numbers.
            let start = self.at;
            while self
                .bytes
                .get(self.at)
                .is_some_and(|b| b.is_ascii_digit() || *b == b'.')
            {
                self.at += 1;
            }
            if self
                .bytes
                .get(self.at)
                .is_some_and(|b| *b == b'e' || *b == b'E')
            {
                self.at += 1;
                if self
                    .bytes
                    .get(self.at)
                    .is_some_and(|b| *b == b'+' || *b == b'-')
                {
                    self.at += 1;
                }
                while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) {
                    self.at += 1;
                }
            }
            std::str::from_utf8(&self.bytes[start..self.at])
                .ok()?
                .parse::<f64>()
                .ok()?
        };
        if !n.is_finite() {
            return None;
        }
        while self.take(b'%') {
            n /= 100.0;
        }
        Some(n)
    }
}

/// Deterministic unit conversions or arithmetic. Invalid, non-finite and
/// physically impossible temperature results are rejected. No timezone guesses.
pub fn instant_answer(input: &str) -> Option<String> {
    let input = input.trim();
    if input.is_empty() || input.len() > 256 {
        return None;
    }
    if let Some(answer) = conversion(input) {
        return Some(answer);
    }
    let source = input
        .replace(['×', 'x'], "*")
        .replace('÷', "/")
        .replace('−', "-")
        .replace(',', ".");
    if !source.bytes().any(|b| b"+-*/^%()".contains(&b)) {
        return None;
    }
    let mut parser = Arithmetic {
        bytes: source.as_bytes(),
        at: 0,
        depth: 0,
    };
    let value = parser.sum()?;
    parser.take(0); // Consume trailing whitespace.
    if parser.at != parser.bytes.len() {
        return None;
    }
    format_number(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scopes_preserve_payload() {
        assert_eq!(
            Query::parse(" APPS: Visual Studio "),
            Query {
                scope: Scope::Apps,
                text: "Visual Studio"
            }
        );
        assert_eq!(
            Query::parse("content Homework"),
            Query {
                scope: Scope::Content,
                text: "Homework"
            }
        );
        assert_eq!(Query::parse("website").scope, Scope::All);
        for name in ["settings", "files", "apps", "web"] {
            assert_eq!(
                Query::parse(name),
                Query {
                    scope: Scope::All,
                    text: name
                }
            );
        }
        assert_eq!(
            Query::parse("  apps "),
            Query {
                scope: Scope::Apps,
                text: ""
            }
        );
        assert_eq!(
            Query::parse("apps:"),
            Query {
                scope: Scope::Apps,
                text: ""
            }
        );
        assert_eq!(
            Query::parse("files \t "),
            Query {
                scope: Scope::Files,
                text: ""
            }
        );
        assert_eq!(
            Query::parse("web:"),
            Query {
                scope: Scope::Web,
                text: ""
            }
        );
        assert!(!Query::parse("web:").allows_files());
        assert!(Query::parse("web:").allows_web());
        assert_eq!(Query::parse("files\u{2003}notes").text, "notes");
    }
    #[test]
    fn ranking_and_aliases() {
        assert!(score("Code", "code", &[]) > score("Code Editor", "code", &[]));
        assert!(score("Visual Studio Code", "studio", &[]) > score("Superstudio", "studio", &[]));
        assert!(score("Visual Studio Code", "code visual", &[]) > 0);
        assert!(score("Visual Studio Code", "vsc", &[]) > 0);
        assert!(
            score("Visual Studio Code", "vscode", &["vscode"])
                > score("Visual Studio Code", "vscode", &[])
        );
        assert_eq!(score("Code", "", &[]), 0);
        assert_eq!(score("Code", "unrelated", &[]), 0);
        assert!(score("日本語 Editor", "日本", &[]) > 0);
        assert_eq!(score("Configurações", "configuracoes", &[]), 120);
        assert_eq!(score("CAFÉ", "cafe", &[]), 120);
        assert_eq!(score("Cafe\u{301}", "café", &[]), 120);
        assert_eq!(score("Editor", "notas", &["Nótas"]), 95);
    }
    #[test]
    fn conversions_match_lumen() {
        for (query, expected) in [
            ("12 inches in cm", "30.48 cm"),
            ("180 C in F", "356 f"),
            ("500ml to l", "0.5 l"),
            ("2 hours in min", "120 min"),
            ("1e3 mm in m", "1 m"),
            ("0 K to C", "-273.15 c"),
            ("-40°F to °C", "-40 °c"),
            ("1,5 kg to g", "1500 g"),
        ] {
            assert_eq!(instant_answer(query).as_deref(), Some(expected), "{query}");
        }
        assert!(instant_answer("1 kg in lb")
            .unwrap()
            .starts_with("2.20462262185"));
    }
    #[test]
    fn arithmetic_precedence_and_completion() {
        for (query, expected) in [
            ("2+3*4", "14"),
            ("2^3^2", "512"),
            ("-2^2", "-4"),
            ("2^-2", "0.25"),
            ("(2+3) × 4", "20"),
            ("50% * 8", "4"),
            ("1e-3+1", "1.001"),
            ("1,5 x 4", "6"),
        ] {
            assert_eq!(instant_answer(query).as_deref(), Some(expected), "{query}");
        }
    }
    #[test]
    fn reject_invalid_or_unbounded_answers() {
        for query in [
            "1/0",
            "0/0",
            "1e999+1",
            "2^9999",
            "2+",
            "(2+3",
            "2 3+4",
            "2+alert(1)",
            "1 kg to cm",
            "-1K to C",
            "-274 C to F",
            "1e999m to km",
            "9am London in Sydney",
            "hello",
            "42",
        ] {
            assert_eq!(instant_answer(query), None, "{query}");
        }
        assert_eq!(
            instant_answer(&format!("{}1{}", "(".repeat(100), ")".repeat(100))),
            None
        );
        assert_ne!(instant_answer("1e-20 * 2"), Some("0".into()));
    }

    #[test]
    fn nonfinite_intermediates_cannot_be_hidden() {
        for query in [
            "1/1e999",
            "1/(1/0)",
            "0*(1/0)",
            "(1e308*1e308)/1e308",
            "1/(2^9999)",
            "1/(1e308+1e308)",
            "1/(1e308- -1e308)",
        ] {
            assert_eq!(instant_answer(query), None, "{query}");
        }
        assert_eq!(
            instant_answer("1/(1e300+1e300)"),
            Some("5.00000000000e-301".into())
        );
    }
}
