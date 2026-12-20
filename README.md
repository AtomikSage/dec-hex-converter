# DEC ↔ HEX Converter

A small local Python program for converting integers between decimal (DEC) and hexadecimal (HEX) number systems.

Two implementations in one repo: **Python** (`python/`) and **Rust** single-exe (`rust/` - prebuilt `.exe` in [Releases](https://github.com/AtomikSage/dec-hex-converter/releases)).

## Features

- DEC → HEX and HEX → DEC conversion;
- positive and negative integers of any length supported by Python;
- optional `0x` prefix;
- choice of lowercase or uppercase HEX letters;
- instant result as you type;
- batch conversion of a list of numbers;
- saving the result to TXT;
- history of the last 200 conversions;
- graphical interface and command-line mode;
- works completely locally, no third-party libraries.

## Run - Python (`python/`)

Requires Python 3.10+. Double-click the `.py` file (or `Запуск.bat`) - the web UI opens at http://localhost:5001

## Run - Rust (`rust/`)

Download the `.exe` from [Releases](https://github.com/AtomikSage/dec-hex-converter/releases) and run it - the web UI opens at http://localhost:5005 (no console window, auto-shutdown when the tab is closed).

Build from source:

```powershell
cd rust
cargo build --release --target x86_64-pc-windows-gnu
```

---

# DEC ↔ HEX Converter

Небольшая локальная программа на Python для перевода целых чисел между десятичной (DEC) и шестнадцатеричной (HEX) системами счисления.

Две реализации в одном репо: **Python** (`python/`) и **Rust** — один `.exe` (`rust/`, готовый файл в [Releases](https://github.com/AtomikSage/dec-hex-converter/releases)).

## Возможности

- перевод DEC → HEX и HEX → DEC;
- положительные и отрицательные целые числа любой поддерживаемой Python длины;
- необязательный префикс `0x`;
- выбор строчных или заглавных HEX-букв;
- мгновенный результат при вводе;
- пакетный перевод списка чисел;
- сохранение результата в TXT;
- история последних 200 преобразований;
- графический интерфейс и режим командной строки;
- работа полностью локально, без сторонних библиотек.

## Запуск — Python (`python/`)

Требуется Python 3.10+. Дважды кликните по `.py`-файлу (или `Запуск.bat`) — веб-интерфейс откроется на http://localhost:5001

## Запуск — Rust (`rust/`)

Скачайте `.exe` из [Releases](https://github.com/AtomikSage/dec-hex-converter/releases) и запустите — веб-интерфейс откроется на http://localhost:5005 (без консольного окна, авто-выключение при закрытии вкладки).

Сборка из исходников:

```powershell
cd rust
cargo build --release --target x86_64-pc-windows-gnu
```
