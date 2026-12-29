//! CrawRAD: the numbers written in a shader, four in each uniform vector.
//!
//! In GLSL each `float` of an array takes a whole vector. A phone has as few as 224 of
//! them for a fragment shader, so one with 260 numbers did not link and the program
//! showed nothing at all.

const NAME: &str = "const_table[";

/// The GLSL `source` reading its table as an array of `vec4`.
pub fn packed(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + 64);
    let mut rest = source;
    while let Some(at) = rest.find(NAME) {
        let (before, found) = rest.split_at(at);
        let inside = &found[NAME.len()..];
        let number = inside.split_once(']').and_then(|(n, after)| Some((n.parse::<usize>().ok()?, after)));
        let Some((number, after)) = number else {
            out.push_str(before);
            out.push_str(NAME);
            rest = inside;
            continue;
        };
        if let Some(line) = before.strip_suffix("uniform float ") {
            out.push_str(line);
            out.push_str(&format!("uniform vec4 {NAME}{}]", number.div_ceil(4)));
        } else {
            let part = ["x", "y", "z", "w"][number % 4];
            out.push_str(before);
            out.push_str(&format!("{NAME}{}].{part}", number / 4));
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The values of the table, made up to whole vectors.
#[cfg(any(test, not(target_arch = "wasm32")))]
pub fn values(table: &[f32]) -> Vec<f32> {
    let mut table = table.to_vec();
    table.resize(table.len().next_multiple_of(4), 0.0);
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_numbers_go_in_each_vector() {
        let source = "uniform float const_table[6];\nvoid main(){ f(vec2(const_table[0], const_table[5])); }";
        let expected = "uniform vec4 const_table[2];\nvoid main(){ f(vec2(const_table[0].x, const_table[1].y)); }";
        assert_eq!(packed(source), expected);
        assert_eq!(values(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).len(), 8);
        assert!(values(&[]).is_empty());
    }

    #[test]
    fn a_shader_with_no_table_is_left_as_it_is() {
        let source = "uniform float live_table[3];\nfloat a = live_table[2];";
        assert_eq!(packed(source), source);
    }
}
