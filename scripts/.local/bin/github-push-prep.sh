#!/usr/bin/env bash
# github-push-prep.sh — выгрузка игры «Пакман» на GitHub.
# Требования: интернет + установленный gh + аутентификация (gh auth login)
#   либо SSH-ключ ~/.ssh/id_ed25519.pub, добавленный в GitHub → Settings → SSH.
# Запуск: GITHUB_USER=<ваш_логин_github> github-push-prep.sh
set -euo pipefail

if [ -z "${GITHUB_USER:-}" ]; then
    echo "Укажите логин GitHub: GITHUB_USER=<логин> $0" >&2
    exit 1
fi
command -v gh >/dev/null || { echo "Нужен gh: sudo pacman -S github-cli"; exit 1; }

# Приватный репозиторий (смените --private на --public по желанию)
gh repo create "$GITHUB_USER/pacman-classic" --private --source "/home/blzx/systems/packages/pacman" --push

echo "Готово. Проверка: gh repo list $GITHUB_USER"