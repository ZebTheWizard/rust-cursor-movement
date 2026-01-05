use crossterm::{
    cursor::{Hide, MoveTo, RestorePosition, SavePosition, Show},
    event::{self, Event, KeyCode, KeyEvent},
    execute,
    terminal::{self, Clear, ClearType},
};
mod guards;
use guards::{HideGuard, RawModeGuard};
use std::{
    io::{self, Write},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use unicode_width::UnicodeWidthStr;

use crate::guards::AlternateScreenGuard;

enum Mode {
    Normal,
    Command,
}

struct Position {
    x: u16,
    y: u16,
}

struct Game {
    mode: Mode,
    should_exit: bool,
    game_objects: Vec<Box<dyn GameObject>>,
}

struct Player {
    position: Position,
}

impl Player {
    fn new() -> Self {
        Self {
            position: Position { x: 0, y: 0 },
        }
    }
}

impl GameObject for Player {
    fn on_key_press(&mut self, code: KeyCode) -> io::Result<()> {
        let (width, height) = terminal::size()?;
        match code {
            KeyCode::Right => {
                if self.position.x == width {
                    self.position.x = 0;
                } else {
                    self.position.x += 1;
                }
            }
            KeyCode::Left => {
                if self.position.x == 0 {
                    self.position.x = width - 1;
                } else {
                    self.position.x -= 1;
                }
            }
            KeyCode::Down => {
                if self.position.y == height {
                    self.position.y = 0;
                } else {
                    self.position.y += 1;
                }
            }
            KeyCode::Up => {
                if self.position.y == 0 {
                    self.position.y = height - 1;
                } else {
                    self.position.y -= 1;
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn draw(&self) -> io::Result<()> {
        execute!(io::stdout(), MoveTo(self.position.x, self.position.y))?;
        print!("█");
        Ok(())
    }
}

trait GameObject {
    fn on_key_press(&mut self, _code: KeyCode) -> io::Result<()> {
        Ok(())
    }
    fn draw(&self) -> io::Result<()> {
        Ok(())
    }
}

impl Game {
    pub fn new() -> Self {
        Self {
            mode: Mode::Normal,
            should_exit: false,
            game_objects: Vec::new(),
        }
    }
    pub fn exit(&mut self) {
        self.should_exit = true
    }
}

fn execute_cmd(game: &mut Game, cmd: &str) -> io::Result<()> {
    print!("\r\n");
    execute!(io::stdout(), Clear(ClearType::CurrentLine))?;
    print!("Command: {}", cmd);
    match cmd {
        "q" => game.exit(),
        _ => {}
    }
    Ok(())
}

fn main() -> io::Result<()> {
    // Activate the guard. Raw mode is now on.
    let _alt_screen_guard = AlternateScreenGuard::new()?;
    let _guard = RawModeGuard::new()?;
    let _hide_guard = HideGuard::new()?;

    let mut game = Game::new();
    let mut command_buffer = String::new();

    game.game_objects.push(Box::new(Player::new()));

    loop {
        execute!(io::stdout(), Clear(ClearType::All), Hide)?;

        let now = SystemTime::now();
        let since_the_epoch = now.duration_since(UNIX_EPOCH).unwrap().as_millis();
        execute!(io::stdout(), MoveTo(0, 0))?;
        print!("\r\nSystem time: {}", since_the_epoch);

        for game_object in game.game_objects.iter() {
            game_object.draw()?;
        }

        let (width, height) = terminal::size()?;

        let sub_command_lines =
            |start: u16, count: usize| ((start as usize) - count / (width as usize)) as u16;

        let clear_command_pane = || -> io::Result<()> {
            execute!(
                io::stdout(),
                MoveTo(0, sub_command_lines(height - 1, command_buffer.width())),
                Clear(ClearType::FromCursorDown),
                RestorePosition
            )
        };

        if let Mode::Command = game.mode {
            execute!(
                io::stdout(),
                SavePosition,
                MoveTo(0, height - 1),
                Clear(ClearType::CurrentLine),
                Show
            )?;
            print!(":{}", command_buffer);
        }

        io::stdout().flush()?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                for game_object in game.game_objects.iter_mut() {
                    game_object.on_key_press(code)?
                }
                match game.mode {
                    Mode::Normal => match code {
                        KeyCode::Char('q') => {
                            print!("\r\nQuitting...");
                            game.exit();
                        }
                        KeyCode::Char(':') => {
                            game.mode = Mode::Command;
                            command_buffer.clear();
                        }
                        KeyCode::Char(c) => {
                            print!("\r\nYou pressed: {}", c);
                        }
                        _ => {}
                    },
                    Mode::Command => match code {
                        KeyCode::Enter => {
                            // Process command here
                            // let final_cmd = command_buffer.clone();
                            game.mode = Mode::Normal;
                            clear_command_pane()?;
                            execute_cmd(&mut game, command_buffer.as_str())?;
                        }
                        KeyCode::Esc => {
                            game.mode = Mode::Normal;
                            clear_command_pane()?
                        }
                        KeyCode::Backspace => {
                            if command_buffer.is_empty() {
                                game.mode = Mode::Normal;
                                clear_command_pane()?;
                            } else {
                                command_buffer.pop();
                            }
                        }
                        KeyCode::Char(c) => {
                            command_buffer.push(c);
                        }
                        _ => {}
                    },
                }
            }
        }

        if game.should_exit {
            break;
        }
    }

    Ok(())
}
