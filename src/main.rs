use std::io::{self, BufRead};
use std::process::ExitCode;

use clap::Parser;
use inquire::Select;
use num_format::{Locale, ToFormattedString};

use token_calculator::cost::estimate;
use token_calculator::helpers::format_usd;
use token_calculator::prices::{find_model_prices, get_provider_models, is_known_provider, PROVIDERS};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The model to use as reference
    #[arg(short, long, default_value = "", help = "The model to use as reference")]
    model: String,

    /// The provider to use
    #[arg(short, long, default_value = "", help = "The provider to use")]
    provider: String,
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

    let provider = if args.provider.is_empty() {
        Select::new("What provider are you using?", PROVIDERS.to_vec())
            .prompt()
            .map_err(|e| e.to_string())?
            .to_string()
    } else {
        args.provider
    };

    if !is_known_provider(&provider) {
        return Err(format!(
            "unknown provider '{}'. Known providers: {}",
            provider,
            PROVIDERS.join(", ")
        ));
    }

    let model = if args.model.is_empty() {
        Select::new("What model are you using?", get_provider_models(&provider))
            .prompt()
            .map_err(|e| e.to_string())?
            .to_string()
    } else {
        args.model
    };

    // Check the model before asking for numbers, so a typo fails fast
    if find_model_prices(&provider, &model).is_none() {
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
