# TelegramWeather

A simple Telegram bot that sends weather updates based on the location you share.

## Features
- Prompts for your bot token on startup if it is missing from `.env`.
- Accepts a location sent directly to the bot in chat.
- Returns the weather for your location with the `/getweather` command.

## Setup and Run
1. Create a new bot via [@BotFather](https://t.me) in Telegram and copy its token.
2. Clone this repository or download the archive from **Releases**, then install the project dependencies.
3. Run the bot:
   ```bash
   [your start command]
   ```
4. If the token is not set in `.env`, the program will ask you to enter it on startup. You can also add it to `.env` ahead of time:
   ```env
   [TOKEN_ENV_VAR]=your_token_from_BotFather
   ```

## Usage
1. Open your chat with the bot and send your location.
2. Run `/getweather` to receive the weather for that location.
