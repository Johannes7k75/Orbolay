use image::ImageReader;
use serde_json::Value;
use std::io::Cursor;
use tray_icon::{
  TrayIconBuilder,
  menu::{self, CheckMenuItem, Menu, MenuItem},
};

use crate::websocket::BridgeMessage;

static DEFAULT_AVATAR: &[u8] = include_bytes!("../assets/discordgrey.png");

pub enum TrayUpdate {
  SetMuted(bool),
  SetDeafened(bool),
}

pub fn run_tray_icon(
  ws_sender: flume::Sender<BridgeMessage>,
  tray_receiver: flume::Receiver<TrayUpdate>,
) {
  if gtk::init().is_err() {
    eprintln!("Failed to initialize GTK for tray icon");
    return;
  }

  println!("Initialized TrayIcon");

  let icon = {
    let img = ImageReader::new(Cursor::new(DEFAULT_AVATAR))
      .with_guessed_format()
      .expect("Failed to guess image format")
      .decode()
      .expect("Failed to decode image")
      .into_rgba8();

    let (width, height) = img.dimensions();
    let rgba = img.into_raw();

    tray_icon::Icon::from_rgba(rgba, width, height).expect("Failed to create icon from RGBA data")
  };

  let tray_menu = Menu::new();

  let mute_item = CheckMenuItem::new("Mute", true, false, None);
  let deaf_item = CheckMenuItem::new("Deafen", true, false, None);
  let separator = menu::PredefinedMenuItem::separator();
  let exit_item = MenuItem::new("Exit", true, None);

  tray_menu
    .append_items(&[&mute_item, &deaf_item, &separator, &exit_item])
    .unwrap();

  let _tray_icon = TrayIconBuilder::new()
    .with_menu(Box::new(tray_menu))
    .with_tooltip("Orbolay")
    .with_icon(icon)
    .build()
    .unwrap();

  println!("TrayIcon built successfully");

  let menu_channel = menu::MenuEvent::receiver();

  let ws_sender_clone = ws_sender.clone();

  loop {
    while gtk::events_pending() {
      gtk::main_iteration();
    }
    while let Ok(update) = tray_receiver.try_recv() {
      match update {
        TrayUpdate::SetMuted(muted) => {
          let _ = mute_item.set_checked(muted);
        }
        TrayUpdate::SetDeafened(deafened) => {
          let _ = deaf_item.set_checked(deafened);
        }
      }
    }

    if let Ok(event) = menu_channel.try_recv() {
      if event.id == mute_item.id() {
        let _ = ws_sender_clone.send(BridgeMessage {
          cmd: "TOGGLE_MUTE".to_string(),
          data: Value::Null,
        });
      } else if event.id == deaf_item.id() {
        let _ = ws_sender_clone.send(BridgeMessage {
          cmd: "TOGGLE_DEAF".to_string(),
          data: Value::Null,
        });
      } else if event.id == exit_item.id() {
        println!("Exiting from tray...");
        std::process::exit(0);
      }
    }

    std::thread::sleep(std::time::Duration::from_millis(100));
  }
}
