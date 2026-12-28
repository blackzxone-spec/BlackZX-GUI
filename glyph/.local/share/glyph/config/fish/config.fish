# UTF-8 locale guard: нужен для корректной отрисовки Unicode/рамок/глифов Nerd Font
if not string match -qi '*utf*8*' -- "$LANG"
    set -gx LANG C.UTF-8
end

# rice и прочее из install.sh лежит в ~/.local/bin, а Arch его в PATH не кладёт
fish_add_path -g ~/.local/bin

if status is-interactive
    # Starship custom prompt
    command -v starship &> /dev/null && starship init fish | source

    # Direnv + Zoxide
    command -v direnv &> /dev/null && direnv hook fish | source
    command -v zoxide &> /dev/null && zoxide init fish --cmd cd | source

    # Better ls
    command -v eza &> /dev/null && alias ls='eza --icons --group-directories-first -1'

    # cava точками, как Glyph Matrix (~/.config/cava/dots); обычные столбики — command cava
    command -v cava &> /dev/null && alias cava ~/.config/cava/dots

    # Abbrs
    abbr lg 'lazygit'
    abbr gd 'git diff'
    abbr ga 'git add .'
    abbr gc 'git commit -am'
    abbr gl 'git log'
    abbr gs 'git status'
    abbr gst 'git stash'
    abbr gsp 'git stash pop'
    abbr gp 'git push'
    abbr gpl 'git pull'
    abbr gsw 'git switch'
    abbr gsm 'git switch main'
    abbr gb 'git branch'
    abbr gbd 'git branch -d'
    abbr gco 'git checkout'
    abbr gsh 'git show'

    abbr l 'ls'
    abbr ll 'ls -l'
    abbr la 'ls -a'
    abbr lla 'ls -la'
    abbr /off ~/.local/bin/off   # выключение ПК: stop-apps + sync + poweroff (fish-abbr; в bash/zsh слэш в имени алиаса недопустим, там работает команда `off` из PATH)
    abbr офф ~/.local/bin/off
    abbr выключение ~/.local/bin/off


    # For jumping between prompts in foot terminal
    function mark_prompt_start --on-event fish_prompt
        echo -en "\e]133;A\e\\"
    end
end

# Обход rtk-lint (rtk 1.3.0): запуск biome по абсолютному пути (rtk passthrough)
alias biome '/home/blzx/.local/bin/biome'

# fastfetch: адаптив вынесен в functions/fastfetch.fish (порог 105: <105 — один столбец без лого,
# >=105 — лого сбоку с запасом от переносов). ff — алиас на неё, без расхождения порогов.
alias ff 'fastfetch'
