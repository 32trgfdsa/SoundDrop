#![windows_subsystem = "windows"]
use native_windows_gui as ui;
use std::{
    cell::Cell,
    env, fs,
    io::{BufRead, BufReader, Read},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
};

fn video(input: &str) -> Option<String> {
    let raw = input.trim();
    let raw = raw
        .strip_prefix("https://")
        .or_else(|| raw.strip_prefix("http://"))
        .unwrap_or(raw);
    let (host, path) = raw.split_once('/')?;
    let path = path.split('#').next()?;
    let (page, query) = path.split_once('?').unwrap_or((path, ""));
    let id = match host.to_ascii_lowercase().as_str() {
        "youtu.be" => page,
        "www.youtube.com" | "youtube.com" | "music.youtube.com" | "m.youtube.com" => match page {
            "watch" => query.split('&').find_map(|s| s.strip_prefix("v="))?,
            _ => page
                .strip_prefix("shorts/")
                .or_else(|| page.strip_prefix("embed/"))
                .or_else(|| page.strip_prefix("live/"))?,
        },
        _ => return None,
    };
    let id = id.trim_end_matches('/');
    (id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
    .then(|| format!("https://www.youtube.com/watch?v={id}"))
}

enum Update {
    Progress(u32),
    Done(Result<String, String>),
}
fn download(url: String, folder: PathBuf, send: impl Fn(Update)) -> Result<String, String> {
    let bin = env::current_exe().unwrap().parent().unwrap().to_owned();
    for tool in ["yt-dlp.exe", "ffmpeg.exe", "ffprobe.exe", "deno.exe"] {
        if !bin.join(tool).is_file() {
            return Err(format!("В папке программы отсутствует {tool}"));
        }
    }
    let mut child = Command::new(bin.join("yt-dlp.exe"))
        .creation_flags(0x08000000)
        .args([
            "--ignore-config",
            "--no-playlist",
            "--no-overwrites",
            "--no-simulate",
            "--encoding",
            "utf-8",
            "--newline",
            "--progress",
            "--progress-template",
            "download:P%(progress._percent_str)s",
            "--print",
            "after_move:F%(filepath)s",
            "--windows-filenames",
            "--match-filter",
            "!is_live",
            "-f",
            "bestaudio/best",
            "-x",
            "--audio-format",
            "mp3",
            "--audio-quality",
            "192K",
            "--ffmpeg-location",
        ])
        .arg(&bin)
        .arg("--js-runtimes")
        .arg(format!("deno:{}", bin.join("deno.exe").display()))
        .arg("-P")
        .arg(&folder)
        .args(["-o", "%(title).100s [%(id)s].%(ext)s", "--"])
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut err = child.stderr.take().unwrap();
    let errors = thread::spawn(move || {
        let mut buf = String::new();
        let _ = err.read_to_string(&mut buf);
        buf
    });
    let mut file = None;
    for line in BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if let Some(path) = line.strip_prefix('F') {
            file = Some(PathBuf::from(path))
        }
        if let Some(p) = line
            .strip_prefix('P')
            .and_then(|s| s.trim().trim_end_matches('%').parse::<f32>().ok())
        {
            send(Update::Progress(p as u32))
        }
    }
    let ok = child.wait().map_err(|e| e.to_string())?.success();
    let detail = errors.join().unwrap_or_default();
    if ok {
        if let Some(path) = file.filter(|p| {
            p.extension().is_some_and(|x| x == "mp3") && p.metadata().is_ok_and(|m| m.len() > 0)
        }) {
            return Ok(path.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    Err(detail.lines().rev().find(|l|l.contains("ERROR")).unwrap_or("Не удалось получить аудио. Проверьте доступность видео и подключение к интернету. Прямые эфиры не поддерживаются.").to_owned())
}

fn main() {
    ui::init().unwrap();
    ui::Font::set_global_family("Segoe UI").unwrap();
    let mut win = ui::Window::default();
    ui::Window::builder()
        .title("SoundDrop   •   YouTube в MP3")
        .size((540, 322))
        .flags(ui::WindowFlags::WINDOW | ui::WindowFlags::VISIBLE | ui::WindowFlags::MINIMIZE_BOX)
        .build(&mut win)
        .unwrap();
    let label = |text: &str, y| {
        let mut l = ui::Label::default();
        ui::Label::builder()
            .parent(&win)
            .text(text)
            .position((24, y))
            .size((492, if y == 268 { 48 } else { 23 }))
            .build(&mut l)
            .unwrap();
        l
    };
    let _title = label("Ссылка на видео YouTube", 18);
    let _dest = label("Сохранить в папку", 98);
    let status = label("Формат MP3   •   192 кбит/с", 268);
    let input = |text: &str, y, w| {
        let mut t = ui::TextInput::default();
        ui::TextInput::builder()
            .parent(&win)
            .text(text)
            .position((24, y))
            .size((w, 32))
            .build(&mut t)
            .unwrap();
        t
    };
    let link = input("", 44, 492);
    let folder = input(
        &PathBuf::from(env::var_os("USERPROFILE").unwrap())
            .join("Music")
            .to_string_lossy(),
        124,
        380,
    );
    let button = |text: &str, x, y, w, h| {
        let mut b = ui::Button::default();
        ui::Button::builder()
            .parent(&win)
            .text(text)
            .position((x, y))
            .size((w, h))
            .build(&mut b)
            .unwrap();
        b
    };
    let browse = button("Обзор…", 412, 123, 104, 34);
    let start = button("Скачать MP3", 24, 180, 302, 42);
    let open = button("Открыть папку", 336, 180, 180, 42);
    let mut bar = ui::ProgressBar::default();
    ui::ProgressBar::builder()
        .parent(&win)
        .position((24, 242))
        .size((492, 10))
        .build(&mut bar)
        .unwrap();
    let notice = ui::Notice::create(&win).unwrap();
    let (tx, rx) = mpsc::channel();
    let busy = Cell::new(false);
    link.set_focus();
    let root = win.handle;
    let handler = ui::full_bind_event_handler(&root, move |evt, data, ctrl| {
        use ui::Event::*;
        match evt {
            OnWindowClose => {
                if busy.get() {
                    if let ui::EventData::OnWindowClose(d) = data {
                        d.close(false);
                    }
                    ui::simple_message("SoundDrop", "Дождитесь окончания загрузки.");
                } else {
                    ui::stop_thread_dispatch()
                }
            }
            OnButtonClick if ctrl == browse => {
                let mut dlg = ui::FileDialog::default();
                if ui::FileDialog::builder()
                    .action(ui::FileDialogAction::OpenDirectory)
                    .build(&mut dlg)
                    .is_ok()
                    && dlg.run(Some(&win))
                {
                    if let Ok(path) = dlg.get_selected_item() {
                        folder.set_text(&path.to_string_lossy())
                    }
                }
            }
            OnButtonClick if ctrl == open => {
                let path = PathBuf::from(folder.text().trim());
                if path.is_absolute() && path.is_dir() {
                    let _ = Command::new("explorer.exe").arg(path).spawn();
                } else {
                    ui::simple_message("SoundDrop", "Папка пока не создана или недоступна.");
                }
            }
            OnButtonClick if ctrl == start && !busy.get() => {
                let Some(url) = video(&link.text()) else {
                    status.set_text("Вставьте ссылку на отдельное видео YouTube.");
                    link.set_focus();
                    return;
                };
                let dir = PathBuf::from(folder.text().trim());
                if !dir.is_absolute() || fs::create_dir_all(&dir).is_err() {
                    status.set_text("Выберите доступную папку для сохранения.");
                    return;
                }
                busy.set(true);
                start.set_enabled(false);
                browse.set_enabled(false);
                folder.set_enabled(false);
                link.set_enabled(false);
                status.set_text("Получаю информацию о видео…");
                bar.set_pos(0);
                let sender = notice.sender();
                let tx = tx.clone();
                thread::spawn(move || {
                    let send = |update| {
                        let _ = tx.send(update);
                        sender.notice();
                    };
                    let result = download(url, dir, &send);
                    send(Update::Done(result));
                });
            }
            OnNotice if ctrl == notice => {
                for event in rx.try_iter() {
                    match event {
                        Update::Progress(p) => {
                            bar.set_pos(p.min(99));
                            status.set_text(&if p >= 100 {
                                "Создаю MP3…".into()
                            } else {
                                format!("Скачиваю аудио…   {p}%")
                            })
                        }
                        Update::Done(result) => {
                            busy.set(false);
                            start.set_enabled(true);
                            browse.set_enabled(true);
                            folder.set_enabled(true);
                            link.set_enabled(true);
                            match result {
                                Ok(name) => {
                                    bar.set_pos(100);
                                    status.set_text(&format!("Готово   •   {name}"))
                                }
                                Err(e) => {
                                    bar.set_pos(0);
                                    status.set_text("Загрузка не удалась.");
                                    ui::error_message("SoundDrop", &e);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    });
    ui::dispatch_thread_events();
    ui::unbind_event_handler(&handler);
}

#[test]
fn links() {
    for link in [
        "https://youtu.be/BaW_jenozKc?si=test",
        "youtube.com/shorts/BaW_jenozKc",
        "https://www.youtube.com/watch?list=X&v=BaW_jenozKc",
    ] {
        assert_eq!(
            video(link).as_deref(),
            Some("https://www.youtube.com/watch?v=BaW_jenozKc")
        );
    }
    for bad in [
        "youtube.com/playlist?list=X",
        "https://youtube.com.example/watch?v=BaW_jenozKc",
        "youtu.be/abcd",
    ] {
        assert!(video(bad).is_none());
    }
}
