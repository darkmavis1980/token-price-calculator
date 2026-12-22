use std::io::{self, BufRead};
use std::process::ExitCode;

use clap::Parser;
use inquire::Select;
use num_format::{Locale, ToFormattedString};

use token_calculator::cost::estimate;
use token_calculator::helpers::format_usd;
use token_calculator::prices::{find_model, provider_models, providers};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The model to use as reference
    #[arg(short, long)]
    model: Option<String>,

    /// The provider to use
    #[arg(short, long)]
    provider: Option<String>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Error: {}", message);
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args = Args::parse();

    let provider = match args.provider {
        Some(provider) => provider,
        None => select("What provider are you using?", providers().collect())?,
    };

    let models = provider_models(&provider).ok_or_else(|| {
        let known: Vec<&str> = providers().collect();
        format!("unknown provider '{}'. Known providers: {}", provider, known.join(", "))
    })?;

    let model = match args.model {
        Some(model) => model,
        None => select("What model are you using?", models.iter().map(|m| m.id).collect())?,
    };

    // Check the model before asking for numbers, so a typo fails fast
    if find_model(&provider, &model).is_none() {
        return Err(format!(
            "unknown model '{}' for provider '{}'. Run without --model to pick from the list",
            model, provider
        ));
    }

    println!("Using model: {}", model);

    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let prompt_tokens = read_number(&mut lines, "Please enter the amount of average prompt tokens")?;
    let completion_tokens = read_number(&mut lines, "Please enter the amount of average completion tokens")?;
    let requests = read_number(&mut lines, "Please enter the amount of requests")?;

    let e = estimate(&provider, &model, prompt_tokens, completion_tokens, requests)
        .map_err(|err| err.to_string())?;

    println!(
        "The prompt tokens will cost: {} USD, for {} tokens generated",
        format_usd(e.input.cost),
        e.input.num_tokens.to_formatted_string(&Locale::en)
    );
    println!(
        "The completion tokens will cost: {} USD, for {} tokens generated",
        format_usd(e.output.cost),
        e.output.num_tokens.to_formatted_string(&Locale::en)
    );
    println!("Total tokens: {}", e.total_tokens.to_formatted_string(&Locale::en));
    println!("Total cost with {}: {} USD", provider, format_usd(e.total_cost));
    Ok(())
}

fn select(question: &str, options: Vec<&str>) -> Result<String, String> {
    Select::new(question, options).prompt().map(str::to_string).map_err(|e| e.to_string())
}

fn read_number(lines: &mut impl Iterator<Item = io::Result<String>>, prompt: &str) -> Result<u64, String> {
    println!("{}", prompt);
    let line = lines
        .next()
        .ok_or_else(|| "unexpected end of input".to_string())?
        .map_err(|e| e.to_string())?;
    let value = line.trim();
    value
        .parse::<u64>()
        .map_err(|_| format!("'{}' is not a whole number of 0 or more", value))
}
