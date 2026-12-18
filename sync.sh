#!/usr/bin/env bash
# Обновление списков пакетов/dconf и (опционально) push в репозиторий
set -euo pipefail
DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

pacman -Qqen > "$DOTFILES_DIR/pkglist.txt"
pacman -Qqem > "$DOTFILES_DIR/aurlist.txt"

if command -v dconf >/dev/null 2>&1 && [ -f "$DOTFILES_DIR/dconf-settings.ini" ]; then
  dconf dump / > "$DOTFILES_DIR/dconf-settings.ini"
fi

git -C "$DOTFILES_DIR" status --short

if [ "${1:-}" = "--push" ]; then
  git -C "$DOTFILES_DIR" add -A
  git -C "$DOTFILES_DIR" commit -m "sync: $(date '+%F %R')"
  git -C "$DOTFILES_DIR" push
fi
