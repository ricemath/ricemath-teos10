//! Emit native results and validate fixture outcomes for the WebAssembly replay.
use core::fmt::Write as _;
use ricemath_teos10::Float;
use ricemath_teos10_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Fallible<T> = Result<T, Box<dyn core::error::Error>>;

fn bits(values: &[f64]) -> Fallible<String> {
    let mut text = String::new();
    for value in values {
        if !text.is_empty() {
            text.push(',');
        }
        write!(text, "{:016x}", value.to_bits())?;
    }
    Ok(text)
}

fn outcome<T: Float>(number: u32, args: &[f64], expected: &str) -> Fallible<(i32, String, String)> {
    let mut out = Vec::new();
    match call::<T>(number, args, &mut out) {
        Ok(()) if expected == "-" => Ok((0, bits(&out)?, "-".into())),
        Err(Fault::Core(fault)) => {
            let detail = fault.detail();
            let bytes: Vec<_> = detail
                .field
                .iter()
                .take_while(|&&b| b != 0)
                .map(|b| b.to_ne_bytes().into_iter().next().unwrap_or(0))
                .collect();
            let field = core::str::from_utf8(&bytes)?;
            let matches = (expected == "NoValue" && detail.code & 255 == 2)
                || (expected.strip_prefix("InvalidInput:") == Some(field)
                    && detail.code & 255 == 1);
            if !matches {
                return Err(
                    format!("expected {expected}, got {} field {field}", detail.code).into(),
                );
            }
            Ok((
                detail.code,
                "-".into(),
                if field.is_empty() {
                    "-".into()
                } else {
                    field.into()
                },
            ))
        }
        other => Err(format!("expected {expected}, got {other:?}").into()),
    }
}

fn argument_columns(name: &str, file: &str) -> &'static [&'static str] {
    if file.starts_with("ct_derivs") {
        return if matches!(name, "ct_first_derivatives" | "pt_first_derivatives") {
            &["sa", "a"]
        } else {
            &["sa", "a", "p"]
        };
    }
    if file.starts_with("entropy_conv")
        || (file.starts_with("ice_props") && name != "pt_from_t_ice")
        || matches!(name, "sigma1" | "sigma2" | "sigma3" | "sigma4")
    {
        return &["a1", "a2"];
    }
    if file.starts_with("ct_props2") || file.starts_with("ct_props3") {
        return &["a1", "a2", "a3"];
    }
    if file.starts_with("freezing2") || file.starts_with("freezing3") {
        return &["a1", "a2"];
    }
    if file.starts_with("freezing_air") {
        return &["sa", "p", "saturation_fraction"];
    }
    if file.starts_with("melting") {
        return &["a1", "a2", "a3", "a4", "a5"];
    }
    if file.starts_with("turner") {
        return &["a1", "a2", "a3", "a4", "a5", "a6"];
    }
    if name == "pt_from_t_ice" {
        return &["a1", "a2", "a3"];
    }
    &["a1", "a2", "a3", "a4", "a5", "a6", "a7"]
}

fn number_args(row: &[&str], columns: &[&str], names: &[&str]) -> Fallible<Vec<f64>> {
    let mut args = Vec::new();
    for name in names {
        let column = columns
            .iter()
            .position(|item| item == name)
            .ok_or("missing column")?;
        let value = *row.get(column).ok_or("missing field")?;
        if value != "-" {
            args.push(value.parse::<f64>()?);
        }
    }
    Ok(args)
}

fn replay<T: Float>(
    file: &str,
    text: &str,
    precision: &str,
    out: &mut impl Write,
    expected_count: usize,
) -> Fallible<usize> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.starts_with('#'));
    let columns: Vec<_> = lines
        .next()
        .ok_or("missing header")?
        .1
        .split('\t')
        .collect();
    let mut count = 0;
    let mut failed = false;
    let mut stderr = io::stderr().lock();
    for (line_number, line) in lines {
        let row: Vec<_> = line.split('\t').collect();
        let field = |name: &str| -> Fallible<&str> {
            let column = columns
                .iter()
                .position(|&c| c == name)
                .ok_or("missing column")?;
            Ok(*row.get(column).ok_or("missing field")?)
        };
        let name = field("function")?;
        let Some(number) = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes())
        else {
            if file.starts_with("ct_props2") || file.starts_with("turner") {
                continue;
            }
            return Err("unknown function".into());
        };
        let mut args = Vec::new();
        if matches!(name, "gibbs" | "gibbs_ice") {
            for order in field("variant")?.split(',') {
                args.push(order.parse::<f64>()?);
            }
        }
        args.extend(number_args(&row, &columns, argument_columns(name, file))?);
        match outcome::<T>(u32::try_from(number)?, &args, field("error")?) {
            Ok((code, results, detail)) => {
                writeln!(
                    out,
                    "R\t{precision}\t{name}\t{file}:{}\t{}\t{code}\t{results}\t{detail}",
                    line_number + 1,
                    bits(&args)?
                )?;
            }
            Err(error) => {
                writeln!(stderr, "{file}:{}: {line}: {error}", line_number + 1)?;
                failed = true;
            }
        }
        count += 1;
    }
    if failed || count != expected_count {
        return Err(
            format!("{file}: {count} rows, expected {expected_count}; failures: {failed}").into(),
        );
    }
    Ok(count)
}

macro_rules! fixtures {
    ($ice:expr, $out:expr, $ty:ty, $precision:literal, $(($folder:literal, $file:literal, $count:literal)),+) => {{
        let mut count = 0;
        $(
            if $ice == ($folder == "data") {
                count += replay::<$ty>($file, include_str!(concat!("../../tests/", $folder, "/", $file)), $precision, $out, $count)?;
            }
        )+
        Ok::<usize, Box<dyn core::error::Error>>(count)
    }};
}

fn replay_f64(ice: bool, out: &mut impl Write) -> Fallible<usize> {
    fixtures!(
        ice,
        out,
        f64,
        "f64",
        ("fixtures", "values.tsv", 4134),
        ("data", "ice_props.tsv", 232),
        ("data", "ice_props2.tsv", 259),
        ("data", "entropy_conv.tsv", 104),
        ("data", "ct_derivs.tsv", 286),
        ("data", "ct_props2.tsv", 111),
        ("data", "ct_props3.tsv", 148),
        ("data", "freezing2.tsv", 79),
        ("data", "freezing3.tsv", 130),
        ("data", "freezing_air.tsv", 110),
        ("data", "melting.tsv", 94),
        ("data", "turner.tsv", 281)
    )
}

fn replay_f32(ice: bool, out: &mut impl Write) -> Fallible<usize> {
    fixtures!(
        ice,
        out,
        f32,
        "f32",
        ("fixtures", "values_f32.tsv", 4134),
        ("data", "ice_props_f32.tsv", 232),
        ("data", "ice_props2_f32.tsv", 259),
        ("data", "entropy_conv_f32.tsv", 104),
        ("data", "ct_derivs_f32.tsv", 286),
        ("data", "ct_props2_f32.tsv", 111),
        ("data", "ct_props3_f32.tsv", 148),
        ("data", "freezing2_f32.tsv", 79),
        ("data", "freezing3_f32.tsv", 130),
        ("data", "freezing_air_f32.tsv", 110),
        ("data", "melting_f32.tsv", 94),
        ("data", "turner_f32.tsv", 281)
    )
}

fn main() -> Fallible<()> {
    let mut out = io::stdout().lock();
    let ice = std::env::args().nth(1).as_deref() == Some("--ice");
    let count = replay_f64(ice, &mut out)? + replay_f32(ice, &mut out)?;
    writeln!(out, "END {count}")?;
    Ok(())
}
