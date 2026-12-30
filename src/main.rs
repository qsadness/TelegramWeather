use teloxide::{
    prelude::*,
    utils::command::BotCommands,
    types::{ButtonRequest, KeyboardButton, KeyboardMarkup, Location, Message}
};
use open_meteo_rs::{forecast, Client, Location as OpenMeteoLocation};
use std::{env, fs, io};
use std::io::Write;
use std::fs::{exists, OpenOptions};

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "These commands are supported:")]
enum Command {
    #[command(description = "Start bot")]
    Start,
    #[command(description = "Get a forecast")]
    GetForecast,
}
#[tokio::main]
async fn main() {
    if !exists(".env").unwrap() {
        println!("Settings file not found, enter the bot token to create it: ");
        let mut token: String = String::new();
        io::stdin().read_line(&mut token).unwrap();
        fs::write(".env", format!("TELOXIDE_TOKEN={}", token)).unwrap();
        println!("Great! Token added.");
    }
    dotenvy::dotenv().ok();
    let bot = Bot::from_env();
    bot.set_my_commands(Command::bot_commands()).await.expect("Cannot set commands");
    let handler = Update::filter_message()
        .branch(
            dptree::entry()
                .filter_command::<Command>()
                .endpoint(answer),
        )
        .branch(
            Message::filter_location()
                .endpoint(handle_location),
        );
    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch().await;
}
async fn answer(bot: Bot, msg: Message, cmd: Command) -> ResponseResult<()> {
    match cmd {
        Command::Start => {
            bot.send_message(msg.chat.id, "To begin, please share your location").await?;
        }
        Command::GetForecast => {
            dotenvy::dotenv().ok();
            if !env::var("LATITUDE").is_ok() || !env::var("LONGITUDE").is_ok() {
                let Some(_location) = msg.location() else {
                    let location_button = KeyboardButton::new("Send location")
                        .request(ButtonRequest::Location);
                    let keyboard = KeyboardMarkup::new(vec![vec![location_button]])
                        .resize_keyboard()
                        .one_time_keyboard();
                    bot.send_message(msg.chat.id, "Location not found, please try sharing it again")
                        .reply_markup(keyboard)
                        .await?;

                    return Ok(());
                };

            }
            let latitude = env::var("LATITUDE").unwrap().parse::<f64>().unwrap();
            let longitude = env::var("LONGITUDE").unwrap().parse::<f64>().unwrap();
            let out: String = get_format_weather(latitude, longitude).await.to_string();
            bot.send_message(msg.chat.id, out).await?;
        }
    }
    Ok(())
}

async fn handle_location(_bot: Bot, _msg: Message, loc: Location) -> ResponseResult<()> {
    let mut file = OpenOptions::new()
        .append(true)
        .open(".env")
        .unwrap();
    if std::fs::read_to_string(".env").unwrap().lines().count() != 3 {
        writeln!(file, "LATITUDE={}\nLONGITUDE={}", loc.latitude, loc.longitude).unwrap();
    }
    Ok(())
}
async fn get_format_weather(lat: f64, lng: f64) -> String {
    let client = Client::new();
    let options = forecast::Options {
        location: OpenMeteoLocation {
            lat,
            lng
        },
        current: vec![
            "temperature_2m".into(),
            "relative_humidity_2m".into(),
            "wind_speed_10m".into(),
            "weather_code".into(),
        ],
        time_zone: Some("Europe/Moscow".into()),
        ..Default::default()
    };

    let forecast = client.forecast(options).await.unwrap();
    if let Some(current) = forecast.current {
        return format!("It is currently {} degrees outside, humidity is {} %, and wind speed is {} km/h",
                       current.values["temperature_2m"].value,
                       current.values["relative_humidity_2m"].value,
                       current.values["wind_speed_10m"].value
        )
    }
    "Failed to get values".to_string()
}