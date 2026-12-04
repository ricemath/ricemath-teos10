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
        let number = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes())
            .ok_or("unknown function")?;
        let mut args = Vec::new();
        if matches!(name, "gibbs" | "gibbs_ice") {
            for order in field("variant")?.split(',') {
                args.push(order.parse::<f64>()?);
            }
        }
        let arity = if name == "pt_from_t_ice" {
            3
        } else if file.starts_with("ice_props") {
            2
        } else {
            7
        };
        for i in 1..=arity {
            let value = field(&format!("a{i}"))?;
            if value != "-" {
                args.push(value.parse::<f64>()?);
            }
        }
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

fn main() -> Fallible<()> {
    let mut out = io::stdout().lock();
    if std::env::args().nth(1).as_deref() == Some("--ice") {
        let mut count = 0;
        macro_rules! ice {
            ($ty:ty, $file:literal, $precision:literal, $count:literal) => {
                count += replay::<$ty>(
                    $file,
                    include_str!(concat!("../../tests/data/", $file)),
                    $precision,
                    &mut out,
                    $count,
                )?;
            };
        }
        ice!(f64, "ice_props.tsv", "f64", 232);
        ice!(f32, "ice_props_f32.tsv", "f32", 232);
        ice!(f64, "ice_props2.tsv", "f64", 259);
        ice!(f32, "ice_props2_f32.tsv", "f32", 259);
        writeln!(out, "END {count}")?;
        return Ok(());
    }
    let a = replay::<f64>(
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
        "f64",
        &mut out,
        4134,
    )?;
    let b = replay::<f32>(
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        "f32",
        &mut out,
        4134,
    )?;
    writeln!(out, "END {}", a + b)?;
    Ok(())
}
