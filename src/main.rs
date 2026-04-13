use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
// use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{env, process};
use tokio::fs::File;
use tokio::io::AsyncReadExt;

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

/*
#[derive(Serialize, Deserialize)]
struct Response {
    choices: Vec<Choice>,
}

#[derive(Serialize, Deserialize)]
struct Choice {
    index: u16,
    message: Message,
    finish_reason: String,
}

#[derive(Serialize, Deserialize)]
struct Message {
    role: Role,
    content: Option<String>,
    tool_calls: Vec<ToolCall>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    Assistant,
}

#[derive(Serialize, Deserialize)]
struct ToolCall {
    id: String,
    #[serde(rename = "tool_calls")]
    tool_call_type: ToolCallType,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ToolCallType {
    Function(FunctionToolCall),
}

#[derive(Serialize, Deserialize)]
struct FunctionToolCall {
    name: FunctionType,
    args: Vec<String>,
}

#[derive(Serialize, Deserialize)]
enum FunctionType {
    Read,
    Write,
}
*/

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);

    let response: Value = client
        .chat()
        .create_byot(json!({
            "messages": [
                {
                    "role": "user",
                    "content": args.prompt
                }
            ],
            "model": "anthropic/claude-haiku-4.5",
            "tools" : [
                {
                    "type": "function",
                    "function": {
                        "name": "Read",
                        "description": "Read and return the contents of a file",
                        "parameters": {
                        "type": "object",
                        "properties": {
                            "file_path": {
                            "type": "string",
                            "description": "The path to the file to read"
                            }
                        },
                        "required": ["file_path"]
                        }
                    }
                }
            ],
        }))
        .await?;

    let message = &response["choices"][0]["message"];

    if let Some(content) = message["content"].as_str() {
        println!("{}", content);
    } else {
        let tool_call = &message["tool_calls"][0]["function"];
        /*
            "tool_calls": [
              {
                "id": "call_abc123",
                "type": "function",
                "function": {
                  "name": "Read",
                  "arguments": "{\"file_path\": \"/path/to/file.txt\"}" <<< embedded JSON content
                }
              }
            ]
        */
        if tool_call["name"] == "Read" {
            if let Some(args) = tool_call["arguments"].as_str() {
                // 'arguments' is a String with "embedded" JSON, so it has
                // to be parsed into a Value manually
                let path_value: serde_json::Value = args.parse().unwrap();
                // and then it can be accessed
                let path = path_value["file_path"].as_str().unwrap();
                let mut file = File::open(path).await?;
                let mut content = String::new();
                let _read = file.read_to_string(&mut content).await?;
                println!("{content}");
            }
        } else {
            todo!("other tool calls")
        }
    }

    Ok(())
}
