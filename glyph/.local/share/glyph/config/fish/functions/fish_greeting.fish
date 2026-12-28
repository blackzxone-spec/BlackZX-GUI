function fish_greeting
    command -v fastfetch &>/dev/null; or return 0
    # Адаптивный логотип/узкое окно обрабатывает функция fastfetch (functions/fastfetch.fish).
    fastfetch
end
