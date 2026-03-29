trait Parse<'a> {
    fn parse_data(&self, input: &'a str) -> Self;
}

struct ServerConfig<'a> {
    address: Option<&'a str>,
    port: Option<&'a str>
}

impl <'a> ServerConfig<'a> {
    pub fn new() -> Self {
        ServerConfig {
            address: None,
            port: None
        }
    }
    fn display(&self) {
        println!("Displaying server configuration...");
        let port = self.port.unwrap_or("8080");
        let address = self.address.unwrap_or("127.0.0.1");

        println!("Server address: {}:{}", address, port);
    }
}

impl <'a> Parse<'a> for ServerConfig<'a> {
    fn parse_data(&self, input: &'a str) -> Self {
        let index = input.find(':').unwrap_or(input.len());
        ServerConfig {
            address: Option::from(&input[..index]),
            port: Option::from(&input[index + 1..])
        }
    }
}

fn load_configuration<'a, T>(instance: &T, input: &'a str) -> T
where
    T: Parse<'a>
{
    println!("Loading configuration...");
    instance.parse_data(input)
}

pub fn run() {
    let server_config = ServerConfig::new();

    {
        let localhost = String::from("localhost:8080");
        server_config.parse_data(&localhost);
    }

    server_config.display();
}