function fastfetch
    # Адаптивный MOTD: узкое окно (half/third foot) — одноколоночный вид без ASCII-арта.
    # Двухколоночный вид с логотипом требует ~93 колонки; порог 105 даёт запас.
    set -l cols (tput cols 2>/dev/null | head -1)
    test -n "$cols"; or set cols $COLUMNS
    test -n "$cols"; or set cols 80

    if test "$cols" -lt 105
        command fastfetch --logo none $argv
    else
        command fastfetch --key-padding-left 3 $argv
    end
end
