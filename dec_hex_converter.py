#!/usr/bin/env python3
"""DEC ↔ HEX — локальный конвертер целых чисел на Python/Tkinter."""

from __future__ import annotations

import argparse
import re
import tkinter as tk
from datetime import datetime
from pathlib import Path
from tkinter import filedialog, messagebox, ttk


def dec_to_hex(value: int, uppercase: bool = True, prefix: bool = False) -> str:
    sign = "-" if value < 0 else ""
    digits = format(abs(value), "X" if uppercase else "x")
    return f"{sign}{'0x' if prefix else ''}{digits}"


def hex_to_dec(text: str) -> int:
    cleaned = re.sub(r"[\s_]", "", text).replace("−", "-")
    match = re.fullmatch(r"([+-]?)(?:0[xX])?([0-9a-fA-F]+)", cleaned)
    if not match:
        raise ValueError("Введите корректное HEX-число, например: FF, 0xFF или -2A")
    sign, digits = match.groups()
    value = int(digits, 16)
    return -value if sign == "-" else value


def parse_dec(text: str) -> int:
    cleaned = re.sub(r"[\s_]", "", text).replace("−", "-")
    if not re.fullmatch(r"[+-]?\d+", cleaned):
        raise ValueError("Введите корректное DEC-число, например: 255 или -42")
    return int(cleaned, 10)


class ConverterApp(tk.Tk):
    def __init__(self) -> None:
        super().__init__()
        self.title("DEC ↔ HEX Converter")
        self.geometry("760x570")
        self.minsize(650, 480)
        self.uppercase = tk.BooleanVar(value=True)
        self.prefix = tk.BooleanVar(value=False)
        self.history: list[str] = []
        self._build_ui()

    def _build_ui(self) -> None:
        style = ttk.Style(self)
        if "vista" in style.theme_names():
            style.theme_use("vista")
        style.configure("Title.TLabel", font=("Segoe UI", 18, "bold"))
        style.configure("Result.TLabel", font=("Consolas", 16, "bold"), foreground="#1769aa")

        root = ttk.Frame(self, padding=18)
        root.pack(fill="both", expand=True)
        ttk.Label(root, text="DEC ↔ HEX Converter", style="Title.TLabel").pack(anchor="w")
        ttk.Label(root, text="Перевод целых чисел без сторонних библиотек").pack(anchor="w", pady=(2, 14))

        notebook = ttk.Notebook(root)
        notebook.pack(fill="both", expand=True)
        single = ttk.Frame(notebook, padding=16)
        batch = ttk.Frame(notebook, padding=16)
        history = ttk.Frame(notebook, padding=16)
        notebook.add(single, text="Одно число")
        notebook.add(batch, text="Пакетный перевод")
        notebook.add(history, text="История")

        self.mode = ttk.Combobox(single, values=["DEC → HEX", "HEX → DEC"], state="readonly", width=20)
        self.mode.current(0)
        self.mode.pack(anchor="w")
        self.mode.bind("<<ComboboxSelected>>", lambda _e: self.convert_single())
        ttk.Label(single, text="Введите число:").pack(anchor="w", pady=(18, 5))
        self.single_input = ttk.Entry(single, font=("Consolas", 14))
        self.single_input.pack(fill="x", ipady=5)
        self.single_input.bind("<KeyRelease>", lambda _e: self.convert_single())
        self.single_input.bind("<Return>", lambda _e: self.convert_single(save=True))

        options = ttk.Frame(single)
        options.pack(fill="x", pady=12)
        ttk.Checkbutton(options, text="A–F заглавные", variable=self.uppercase, command=self.convert_single).pack(side="left")
        ttk.Checkbutton(options, text="Префикс 0x", variable=self.prefix, command=self.convert_single).pack(side="left", padx=16)
        ttk.Label(single, text="Результат:").pack(anchor="w")
        self.single_result = ttk.Label(single, text="—", style="Result.TLabel", wraplength=620)
        self.single_result.pack(anchor="w", pady=(6, 12))
        self.single_status = ttk.Label(single, foreground="#b3261e", wraplength=620)
        self.single_status.pack(anchor="w")
        buttons = ttk.Frame(single)
        buttons.pack(fill="x", pady=18)
        ttk.Button(buttons, text="Копировать", command=self.copy_result).pack(side="left")
        ttk.Button(buttons, text="В историю", command=lambda: self.convert_single(save=True)).pack(side="left", padx=8)
        ttk.Button(buttons, text="Очистить", command=self.clear_single).pack(side="left")

        ttk.Label(batch, text="По одному числу в строке. Комментарии после # пропускаются.").pack(anchor="w")
        self.batch_mode = ttk.Combobox(batch, values=["DEC → HEX", "HEX → DEC"], state="readonly", width=20)
        self.batch_mode.current(0)
        self.batch_mode.pack(anchor="w", pady=10)
        panes = ttk.Frame(batch)
        panes.pack(fill="both", expand=True)
        self.batch_input = tk.Text(panes, width=25, font=("Consolas", 11), undo=True)
        self.batch_output = tk.Text(panes, width=25, font=("Consolas", 11), state="disabled")
        self.batch_input.pack(side="left", fill="both", expand=True, padx=(0, 5))
        self.batch_output.pack(side="left", fill="both", expand=True, padx=(5, 0))
        batch_buttons = ttk.Frame(batch)
        batch_buttons.pack(fill="x", pady=10)
        ttk.Button(batch_buttons, text="Преобразовать", command=self.convert_batch).pack(side="left")
        ttk.Button(batch_buttons, text="Сохранить результат", command=self.save_batch).pack(side="left", padx=8)

        self.history_text = tk.Text(history, font=("Consolas", 10), state="disabled")
        self.history_text.pack(fill="both", expand=True)
        history_buttons = ttk.Frame(history)
        history_buttons.pack(fill="x", pady=(10, 0))
        ttk.Button(history_buttons, text="Очистить историю", command=self.clear_history).pack(side="left")
        self.single_input.focus_set()

    def convert_single(self, save: bool = False) -> None:
        text = self.single_input.get().strip()
        if not text:
            self.single_result.config(text="—")
            self.single_status.config(text="")
            return
        try:
            if self.mode.get() == "DEC → HEX":
                result = dec_to_hex(parse_dec(text), self.uppercase.get(), self.prefix.get())
            else:
                result = str(hex_to_dec(text))
            self.single_result.config(text=result)
            self.single_status.config(text="")
            if save:
                self.add_history(f"{text}  →  {result}")
        except ValueError as exc:
            self.single_result.config(text="—")
            self.single_status.config(text=str(exc))

    def copy_result(self) -> None:
        result = self.single_result.cget("text")
        if result != "—":
            self.clipboard_clear()
            self.clipboard_append(result)
            self.single_status.config(text="Скопировано в буфер обмена", foreground="#18794e")

    def clear_single(self) -> None:
        self.single_input.delete(0, "end")
        self.single_result.config(text="—")
        self.single_status.config(text="")
        self.single_input.focus_set()

    def convert_batch(self) -> None:
        output: list[str] = []
        for number, line in enumerate(self.batch_input.get("1.0", "end").splitlines(), 1):
            source = line.split("#", 1)[0].strip()
            if not source:
                continue
            try:
                if self.batch_mode.get() == "DEC → HEX":
                    result = dec_to_hex(parse_dec(source), self.uppercase.get(), self.prefix.get())
                else:
                    result = str(hex_to_dec(source))
                output.append(result)
                self.add_history(f"{source}  →  {result}")
            except ValueError as exc:
                output.append(f"ОШИБКА [строка {number}]: {exc}")
        self._set_text(self.batch_output, "\n".join(output))

    def save_batch(self) -> None:
        content = self.batch_output.get("1.0", "end").strip()
        if not content:
            messagebox.showinfo("Нет данных", "Сначала выполните пакетное преобразование.")
            return
        path = filedialog.asksaveasfilename(defaultextension=".txt", filetypes=[("Текстовый файл", "*.txt")])
        if path:
            Path(path).write_text(content + "\n", encoding="utf-8")
            messagebox.showinfo("Сохранено", f"Результат сохранён:\n{path}")

    def add_history(self, entry: str) -> None:
        stamped = f"{datetime.now():%H:%M:%S}   {entry}"
        self.history.insert(0, stamped)
        del self.history[200:]
        self._set_text(self.history_text, "\n".join(self.history))

    def clear_history(self) -> None:
        self.history.clear()
        self._set_text(self.history_text, "")

    @staticmethod
    def _set_text(widget: tk.Text, content: str) -> None:
        widget.config(state="normal")
        widget.delete("1.0", "end")
        widget.insert("1.0", content)
        widget.config(state="disabled")


def main() -> None:
    parser = argparse.ArgumentParser(description="Конвертер целых чисел DEC ↔ HEX")
    parser.add_argument("value", nargs="?", help="Число для перевода")
    parser.add_argument("--to-dec", action="store_true", help="Интерпретировать значение как HEX")
    parser.add_argument("--prefix", action="store_true", help="Добавить 0x при переводе в HEX")
    args = parser.parse_args()
    if args.value is not None:
        try:
            print(hex_to_dec(args.value) if args.to_dec else dec_to_hex(parse_dec(args.value), prefix=args.prefix))
        except ValueError as exc:
            parser.error(str(exc))
    else:
        ConverterApp().mainloop()


if __name__ == "__main__":
    main()
