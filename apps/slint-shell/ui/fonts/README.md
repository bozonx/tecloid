`TecloidEmoji.ttf` is Noto Color Emoji (CBDT) with a renamed family. `TecloidSymbols.ttf`
contains outlines from Noto Sans, Noto Sans Symbols, Noto Sans Symbols 2, Noto Sans Math,
Noto Sans Kannada, Noto Sans Mono and Noto Sans CJK JP. Both fonts are distributed
under [SIL Open Font License 1.1](OFL.txt).

The symbol outlines are copyright 2022 The Noto Project Authors and Google LLC,
and copyright 2014–2021 Adobe. The generated font retains the upstream notices in
its name table.

When the UTF Symbols or Kaomoji entries change, regenerate the font using FontTools.
Pass the directory containing the regular Noto TTFs and the regular Noto Sans CJK
collection (Noto Sans CJK JP is face 0).

```sh
python3 apps/slint-shell/ui/fonts/build-symbols.py /path/to/noto /path/to/NotoSansCJK-Regular.ttc
```
