use std::{io, thread};

use anyhow::Result;
use mio::{Events, Interest, Poll, Token};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use yubitui::{
    app::App,
    event::{Event, EventHandler},
    handlers::handle_key_events,
    tui::Tui,
};

fn main() -> Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(1_000);
    let mut tui = Tui::new(terminal, events);
    tui.init()?;

    let mut app = App::new(tui.events.sender.clone())?;

    thread::spawn({
        let sender = tui.events.sender.clone();
        move || {
            if let Ok(monitor) = udev::MonitorBuilder::new()
                && let Ok(subsystem) = monitor.match_subsystem("usb")
                && let Ok(mut socket) = subsystem.listen()
            {
                let mut poll = Poll::new().unwrap();
                let mut events = Events::with_capacity(1024);
                poll.registry()
                    .register(&mut socket, Token(0), Interest::READABLE)
                    .unwrap();

                loop {
                    if poll.poll(&mut events, None).is_ok() {
                        for event in &events {
                            if event.token() == Token(0) {
                                let _ = sender.send(Event::DevicePluggedUnplugged);
                            }
                        }
                    }
                }
            }
        }
    });

    while app.running {
        tui.draw(&mut app)?;
        match tui.events.next()? {
            Event::Tick => app.tick(),
            Event::Key(key_event) => {
                handle_key_events(key_event, &mut app, tui.events.sender.clone());
            }
            Event::Notification(notification) => {
                app.notifications.push(notification);
            }
            Event::DevicePluggedUnplugged => {
                app.refresh();
            }
            _ => {}
        }
    }

    tui.exit()?;

    Ok(())
}
