//! `tools/codegen timezones`: boot/bootdata/hivetz.inf, the daylight rules of the zones
//! hivesft.inf declares, from Wine's kernelbase.rgs.
//!
//! hivesft.inf (ReactOS) has one rule per zone, some of them years out of date, and no
//! `Dynamic DST` key, so every year got that one rule. Wine's file has the current rule and one
//! per year where they changed. A shared zone keeps ReactOS's translated texts. A zone only Wine
//! has is added with Wine's English ones; one only ReactOS has is left alone. hivetz.inf must follow hivesft.inf in the hive list: the
//! later value wins.
use std::collections::BTreeMap;
use std::fmt::Write;

const ZONES: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones";
/// The setup wizard lists zones by `Index`. hivesft.inf's end at 300; the added ones follow.
const FIRST_NEW_INDEX: usize = 1000;
/// REG_TZI_FORMAT: three biases and two SYSTEMTIMEs.
const TZI_BYTES: usize = 44;

#[derive(Default, Debug, PartialEq)]
struct Zone {
    /// `Display`, `Dlt` and `Std`.
    texts: BTreeMap<String, String>,
    tzi: Option<Vec<u8>>,
    years: BTreeMap<u32, Vec<u8>>,
    first: Option<u32>,
    last: Option<u32>,
}

fn rule(hex: &str, at: &str) -> Result<Vec<u8>, String> {
    let bytes = (0..hex.len() / 2)
        .map(|i| hex.get(i * 2..i * 2 + 2).and_then(|b| u8::from_str_radix(b, 16).ok()))
        .collect::<Option<Vec<u8>>>();
    match bytes {
        Some(b) if b.len() == TZI_BYTES && hex.len() == TZI_BYTES * 2 => Ok(b),
        _ => Err(format!("{at}: not a {TZI_BYTES}-byte rule: {hex}")),
    }
}

fn unquote(s: &str) -> &str {
    let s = s.trim();
    s.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')).unwrap_or(s)
}

/// The zones of a .rgs file: the keys under `Time Zones`, by nesting.
fn parse_rgs(text: &str) -> Result<BTreeMap<String, Zone>, String> {
    let mut zones: BTreeMap<String, Zone> = BTreeMap::new();
    let mut path: Vec<String> = Vec::new();
    let mut pending = String::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        match line {
            "" => continue,
            "{" => {
                path.push(std::mem::take(&mut pending));
                continue;
            }
            "}" => {
                path.pop().ok_or(format!("line {}: unmatched }}", n + 1))?;
                continue;
            }
            _ => {}
        }
        let Some(value) = line.strip_prefix("val ") else {
            let key = ["NoRemove ", "ForceRemove "].iter().find_map(|p| line.strip_prefix(p)).unwrap_or(line);
            pending = unquote(key).to_string();
            continue;
        };
        let Some(at) = path.iter().position(|k| k == "Time Zones") else { continue };
        let (Some(zone), sub) = (path.get(at + 1), path.get(at + 2)) else { continue };
        let at = format!("line {} ({zone})", n + 1);
        let (name, rest) = value.split_once(" = ").ok_or(format!("{at}: no value"))?;
        let (kind, data) = rest.trim().split_once(' ').unwrap_or((rest.trim(), ""));
        let (name, data) = (unquote(name), unquote(data));
        let zone = zones.entry(zone.clone()).or_default();
        let number = || data.parse::<u32>().map_err(|_| format!("{at}: {name} is not a number: {data}"));
        match (sub.map(String::as_str), name, kind) {
            (None, "TZI", "b") => zone.tzi = Some(rule(data, &at)?),
            (None, "Display" | "Dlt" | "Std", "s") => {
                if data.contains(['"', '%']) {
                    return Err(format!("{at}: {name} needs quoting in a setup file: {data}"));
                }
                zone.texts.insert(name.to_string(), data.to_string());
            }
            // MUI_*: resources of a tzres.dll we do not have.
            (None, ..) => {}
            (Some("Dynamic DST"), "FirstEntry", "d") => zone.first = Some(number()?),
            (Some("Dynamic DST"), "LastEntry", "d") => zone.last = Some(number()?),
            (Some("Dynamic DST"), year, "b") => {
                let year = year.parse().map_err(|_| format!("{at}: not a year: {year}"))?;
                zone.years.insert(year, rule(data, &at)?);
            }
            (Some(sub), ..) => return Err(format!("{at}: unexpected {sub}\\{name}")),
        }
    }
    if !path.is_empty() {
        return Err("unbalanced braces".into());
    }
    for (name, z) in &zones {
        let range = z.years.keys().next().copied().zip(z.years.keys().last().copied());
        if z.tzi.is_none() {
            return Err(format!("{name}: no TZI"));
        }
        // Readers walk FirstEntry..=LastEntry, so a gap would be a year without a rule.
        if range != z.first.zip(z.last) || range.is_some_and(|(a, b)| (b - a) as usize + 1 != z.years.len()) {
            return Err(format!("{name}: FirstEntry/LastEntry do not match its years"));
        }
    }
    Ok(zones)
}

/// The zones a setup file gives a `TZI` value.
fn inf_zones(inf: &str) -> Vec<&str> {
    let prefix = format!("HKLM,\"{ZONES}\\");
    inf.lines()
        .filter_map(|l| l.trim_end().strip_prefix(prefix.as_str())?.split_once("\",\"TZI\","))
        .map(|(zone, _)| zone)
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("0x{b:02x}")).collect::<Vec<_>>().join(",")
}

pub fn generate(rgs: &str, hivesft: &str) -> Result<String, String> {
    let wine = parse_rgs(rgs)?;
    let mut out = String::from(
        "; Generated by `tools/codegen timezones` from dll/win32/kernelbase/wine/kernelbase.rgs (Wine)\n\
         ; for the zones of hivesft.inf. Do not edit. It must follow hivesft.inf in the hive list.\n\
         [Version]\nSignature = \"$Windows NT$\"\n\n[AddReg]\n",
    );
    let ours = inf_zones(hivesft);
    let (mut shared, mut added) = (0, 0);
    for (name, zone) in &wine {
        let key = format!("HKLM,\"{ZONES}\\{name}");
        out.push('\n');
        // Registry key names ignore case, and the two files do not agree on it.
        if ours.iter().any(|o| o.eq_ignore_ascii_case(name)) {
            shared += 1;
        } else {
            if zone.texts.len() != 3 {
                return Err(format!("{name}: no Display, Dlt or Std"));
            }
            for (value, text) in &zone.texts {
                let _ = writeln!(out, "{key}\",\"{value}\",0x00000000,\"{text}\"");
            }
            let _ = writeln!(out, "{key}\",\"Index\",0x00010001,{}", FIRST_NEW_INDEX + added);
            added += 1;
        }
        let _ = writeln!(out, "{key}\",\"TZI\",0x00000001,{}", hex(zone.tzi.as_deref().unwrap_or_default()));
        if let Some((first, last)) = zone.first.zip(zone.last) {
            let key = format!("{key}\\Dynamic DST\"");
            let _ = writeln!(out, "{key},\"FirstEntry\",0x00010001,{first}\n{key},\"LastEntry\",0x00010001,{last}");
            for (year, rule) in &zone.years {
                let _ = writeln!(out, "{key},\"{year}\",0x00000001,{}", hex(rule));
            }
        }
    }
    if shared == 0 {
        return Err("no zone is in both files".into());
    }
    // .gitattributes checks .inf files out with CRLF, and --check compares bytes.
    Ok(out.replace('\n', "\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "e001000000000000c4ffffff00000b0000000100020000000000000000000300000002000200000000000000";
    const B: &str = "e001000000000000c4ffffff00000a0000000500020000000000000000000400000001000200000000000000";
    const INF: &str = "HKLM,\"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Time Zones\\P\",\"TZI\",0x00000001,\\\n0x00\n\
                       HKLM,\"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Time Zones\\Ours\",\"TZI\",0x00000001,\\\n0x00\n";

    fn rgs(years: &str, first: u32, last: u32) -> String {
        format!(
            "HKLM\n{{\n NoRemove Software\n {{\n 'Time Zones'\n {{\n 'P'\n {{\n val 'Std' = s 'P'\n val 'TZI' = b {A}\n \
             'Dynamic DST'\n {{\n {years}\n val 'FirstEntry' = d {first}\n val 'LastEntry' = d {last}\n }}\n }}\n \
             Wines\n {{\n val 'Display' = s '(UTC) W'\n val 'Dlt' = s 'WD'\n val 'Std' = s 'WS'\n val 'TZI' = b {A}\n }}\n }}\n }}\n}}\nHKLM\n{{\n 'Other'\n {{\n val 'TZI' = s 'x'\n }}\n}}\n"
        )
    }

    #[test]
    fn shared_zones_get_the_current_rule_and_their_years() {
        let out = generate(&rgs(&format!("val '2006' = b {B}\n val '2007' = b {A}"), 2006, 2007), INF).unwrap();
        assert!(out.contains("Time Zones\\P\",\"TZI\",0x00000001,0xe0,0x01,"));
        assert!(out.contains("\\P\\Dynamic DST\",\"FirstEntry\",0x00010001,2006\r\n"));
        assert!(out.contains("\\P\\Dynamic DST\",\"LastEntry\",0x00010001,2007\r\n"));
        assert!(out.contains("\\P\\Dynamic DST\",\"2006\",0x00000001,0xe0,"));
        // A shared zone keeps our texts, a new one brings Wine's, and one only we have is not touched.
        assert!(!out.contains("\\P\",\"Std\"") && !out.contains("Ours"));
        assert!(out.contains("\\Wines\",\"Std\",0x00000000,\"WS\"") && out.contains("\\Wines\",\"TZI\""));
        assert!(out.contains("\\Wines\",\"Index\",0x00010001,1000\r\n"));
    }

    #[test]
    fn a_gap_a_wrong_range_and_a_short_rule_are_errors() {
        assert!(generate(&rgs(&format!("val '2005' = b {B}\n val '2007' = b {A}"), 2005, 2007), INF).is_err());
        assert!(generate(&rgs(&format!("val '2007' = b {A}"), 2006, 2007), INF).is_err());
        assert!(generate(&rgs("val '2007' = b e001", 2007, 2007), INF).is_err());
    }

    #[test]
    fn no_common_zone_is_an_error() {
        assert!(generate(&rgs(&format!("val '2007' = b {A}"), 2007, 2007), "").is_err());
    }
}
