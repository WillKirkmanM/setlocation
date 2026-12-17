use clap::Parser;
#[derive(Parser)]
#[command(
    version,
    about = "The SetLocation Command Changes the Current Working Directory",
    after_help = "Example  setlocation /a /b /a /b"
)]
struct Cli {
    #[arg(required=true,num_args=3..,allow_negative_numbers=true,value_names=["CURRENT","DEST","DIR"],action=clap::ArgAction::Set)]
    values: Vec<String>,
}

fn evaluate(a: &[String]) -> Result<String, String> {
    if a.len() < 3 {
        return Err("Expected CURRENT DEST DIR...".into());
    }
    let s = a[0].as_str();
    let t = a[1].as_str();
    let dest = if t == "." { s } else { t };
    let result = a[2..]
        .iter()
        .find(|x| x.eq_ignore_ascii_case(dest))
        .ok_or("Unknown location")?;
    Ok(result.to_string())
}
fn main() {
    let cli = Cli::parse();
    match evaluate(&cli.values) {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            evaluate(&[
                "/a".to_owned(),
                "/b".to_owned(),
                "/a".to_owned(),
                "/b".to_owned()
            ])
            .unwrap(),
            "/b"
        );
    }
    #[test]
    fn second_case() {
        assert_eq!(
            evaluate(&["/x".to_owned(), ".".to_owned(), "/x".to_owned()]).unwrap(),
            "/x"
        );
    }
    #[test]
    fn missing_input() {
        assert!(evaluate(&[]).is_err());
    }
}
