# DEC ↔ HEX Converter

A small local Python program for converting integers between decimal (DEC) and hexadecimal (HEX) number systems.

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

## Requirements

- Windows 10/11;
- Python 3.10 or newer with the Tkinter component (included in the standard Python installer).

## Running the GUI

Double-click `dec_hex_converter.py` or run:

```powershell
py dec_hex_converter.py
```

## Examples

| Input | Direction | Result |
|---|---|---|
| `255` | DEC → HEX | `FF` |
| `255` + prefix | DEC → HEX | `0xFF` |
| `-42` | DEC → HEX | `-2A` |
| `FF` | HEX → DEC | `255` |
| `0xFF` | HEX → DEC | `255` |
| `-2A` | HEX → DEC | `-42` |

Spaces and `_` characters inside numbers are ignored.

## Batch conversion

Open the **"Batch conversion"** tab, choose the direction and paste one number per line:

```text
10
255
4096
-42
```

Text after `#` is treated as a comment and skipped. An error in one line does not stop the processing of the others.

## Command line

DEC → HEX:

```powershell
py dec_hex_converter.py 255
py dec_hex_converter.py 255 --prefix
```

HEX → DEC:

```powershell
py dec_hex_converter.py FF --to-dec
py dec_hex_converter.py 0xFF --to-dec
```

## Limitations

The program works with **integers**. Fractional values and automatic two's complement conversion are not supported: a negative number is written with a minus sign.

---

# DEC ↔ HEX Converter

Небольшая локальная программа на Python для перевода целых чисел между десятичной (DEC) и шестнадцатеричной (HEX) системами счисления.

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

## Требования

- Windows 10/11;
- Python 3.10 или новее с компонентом Tkinter (в обычном установщике Python он включён).

## Запуск графического интерфейса

Дважды щёлкните по `dec_hex_converter.py` или выполните:

```powershell
py dec_hex_converter.py
```

## Примеры

| Ввод | Направление | Результат |
|---|---|---|
| `255` | DEC → HEX | `FF` |
| `255` + префикс | DEC → HEX | `0xFF` |
| `-42` | DEC → HEX | `-2A` |
| `FF` | HEX → DEC | `255` |
| `0xFF` | HEX → DEC | `255` |
| `-2A` | HEX → DEC | `-42` |

Пробелы и символы `_` внутри чисел игнорируются.

## Пакетный перевод

Откройте вкладку **«Пакетный перевод»**, выберите направление и вставьте по одному числу в строку:

```text
10
255
4096
-42
```

Текст после `#` считается комментарием и пропускается. Ошибка в одной строке не останавливает обработку остальных.

## Командная строка

DEC → HEX:

```powershell
py dec_hex_converter.py 255
py dec_hex_converter.py 255 --prefix
```

HEX → DEC:

```powershell
py dec_hex_converter.py FF --to-dec
py dec_hex_converter.py 0xFF --to-dec
```

## Ограничения

Программа работает с **целыми числами**. Дробные значения и автоматический перевод дополнительного кода (two's complement) не поддерживаются: отрицательное число записывается со знаком минус.
