use std::env;
use std::fs;
use std::path::Path;

pub struct AocHttpClient {
    session_token: String,
    year: u32,
    day: u32,
}

impl AocHttpClient {
    /// Creates a new AocHttpClient instance.
    /// Retrieves the session token from the ADVENTOFCODESESSIONTOKEN environment variable.
    pub fn new(day: u32, year: u32) -> Result<Self, Box<dyn std::error::Error>> {
        let session_token = env::var("ADVENTOFCODESESSIONTOKEN")
            .map_err(|_| "ADVENTOFCODESESSIONTOKEN environment variable not set")?;

        Ok(AocHttpClient {
            session_token,
            year,
            day,
        })
    }

    /// Retrieve input file synchronously.
    pub fn retrieve_file(&self) -> Result<String, Box<dyn std::error::Error>> {
        let rt = tokio::runtime::Runtime::new()?;
        rt.block_on(self.retrieve_file_async())
    }

    /// Retrieve input file asynchronously.
    async fn retrieve_file_async(&self) -> Result<String, Box<dyn std::error::Error>> {
        let file_name = format!("input_{}_{:02}.txt", self.year, self.day);
        let path = "../../../Input/";
        let full_path = format!("{}{}", path, file_name);

        // If file exists, read from disk
        if Path::new(&full_path).exists() {
            let content = fs::read_to_string(&full_path)?;
            return Ok(content);
        }

        // Fetch from Advent of Code
        let url = format!(
            "https://adventofcode.com/{}/day/{}/input",
            self.year, self.day
        );

        let client = reqwest::Client::new();
        let response = client
            .get(&url)
            .header("Cookie", format!("session={}", self.session_token))
            .send()
            .await?;

        let response = response.error_for_status()?;
        let output = response.text().await?;

        // Create directory if it doesn't exist
        fs::create_dir_all(path).ok();

        // Save the file
        fs::write(&full_path, &output)?;

        Ok(output)
    }
}
