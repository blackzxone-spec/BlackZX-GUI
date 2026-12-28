#
# ~/.bashrc
#

# If not running interactively, don't do anything
[[ $- != *i* ]] && return

alias ls='ls --color=auto'
alias grep='grep --color=auto'
PS1='[\u@\h \W]\$ '
export PATH="$HOME/.local/bin:$PATH"

alias vision-on='basalt-mode on'
alias vision-off='basalt-mode off'
. "$HOME/.cargo/env"

export PATH="$HOME/.local/bin:$PATH"
alias pi-ssh="ssh -t blzx@192.168.1.85 tmux new-session -A -s main"
alias ntfy="curl -s \"https://ntfy.sh/pi-sanches-cb751321b6e9ef3b/json\" | jq -r .message"
alias nc110="ssh blackzx2@192.168.1.40"

# Обход rtk-lint (rtk 1.3.0): запуск biome по абсолютному пути (rtk passthrough)
alias biome="/home/blzx/.local/bin/biome"

# fastfetch: адаптивная вёрстка (узкие панели <95 — лого сверху, без переносов)
alias fastfetch='ff'
