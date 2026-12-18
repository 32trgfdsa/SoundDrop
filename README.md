# SoundDrop

Приложение на Rust для Windows x64. Вставьте ссылку на YouTube, выберите папку и сохраните звук в MP3 с битрейтом 192 кбит/с.

## Установка и запуск

1. Скачайте архив **SoundDrop-1.0.0-windows-x64.zip** из [релиза для Windows](https://github.com/32trgfdsa/SoundDrop/releases/tag/v1.0.0).
2. Распакуйте архив целиком и запустите `SoundDrop.exe`. Оставьте все пять файлов EXE в одной папке.
3. Вставьте ссылку на видео или Shorts. Кнопкой «Обзор…» можно изменить папку сохранения. По умолчанию используется папка Music в профиле Windows.
4. Нажмите «Скачать MP3». Когда появится «Готово», нажмите «Открыть папку».

Приложение обрабатывает одно видео за раз, даже если ссылка содержит плейлист. Активные трансляции и вход в аккаунт не поддерживаются. Для скачивания нужен доступ к YouTube.

## Сборка из исходников

Для сборки в Windows с установленным rustup выполните в корне репозитория

```powershell
rustup toolchain install stable-gnu --profile minimal
cargo +stable-gnu test --release --locked
cargo +stable-gnu build --release --locked
```

Файл `target/release/SoundDrop.exe` можно скопировать в распакованную папку релиза вместо готового приложения.

## Вспомогательные программы

В выпуск 1.0.0 входят [yt-dlp](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.12), [Deno](https://www.npmjs.com/package/@deno/win32-x64/v/2.9.9), [FFmpeg](https://www.npmjs.com/package/@ffmpeg-installer/win32-x64/v/4.1.0) и [FFprobe](https://www.npmjs.com/package/@ffprobe-installer/win32-x64/v/5.1.0). У каждого компонента своя лицензия.

Если после изменений на YouTube загрузка перестала работать, замените `yt-dlp.exe` на файл из [последнего выпуска yt-dlp](https://github.com/yt-dlp/yt-dlp/releases/latest).
