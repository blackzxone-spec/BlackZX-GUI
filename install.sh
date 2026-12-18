#!/usr/bin/env bash
# Развёртывание dotfiles на чистом CachyOS (запуск от обычного пользователя с sudo)
set -euo pipefail
DOTFILES_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Ровно эти 9 модулей (см. ~/.cache/dotfiles_job/modules.txt на исходной машине)
MODULES=(applications apps glyph scripts shell terminal themes wallpapers waybar)
GLYPH_LINKS=(hypr kitty qtengine)

# 1. База: git + stow (stow на исходной машине собран локально, в pkglist.txt его нет)
sudo pacman -Syu --needed --noconfirm git stow

# 2. Пакеты из официальных репозиториев
if [ -s "$DOTFILES_DIR/pkglist.txt" ]; then
  sudo pacman -S --needed --noconfirm - < "$DOTFILES_DIR/pkglist.txt"
fi

# 3. AUR-пакеты через paru или yay (предупреждение, если ни одного нет)
if [ -s "$DOTFILES_DIR/aurlist.txt" ]; then
  if command -v paru >/dev/null 2>&1; then
    paru -S --needed --noconfirm - < "$DOTFILES_DIR/aurlist.txt"
  elif command -v yay >/dev/null 2>&1; then
    yay -S --needed --noconfirm - < "$DOTFILES_DIR/aurlist.txt"
  else
    echo "WARN: paru/yay не найдены — AUR-пакеты пропущены: $(tr '\n' ' ' < "$DOTFILES_DIR/aurlist.txt")"
  fi
fi

# 4. Подстановка чужого HOME: пути к обоям в glyph-конфигах
if [ "$HOME" != "/home/blzx" ]; then
  grep -rl '/home/blzx/Pictures/Wallpapers' "$DOTFILES_DIR/glyph" 2>/dev/null |
    xargs -r sed -i "s|/home/blzx/Pictures/Wallpapers|$HOME/Pictures/Wallpapers|g"
fi

# 5. Конфликтующие обычные файлы/папки (не-симлинки) -> *.bak перед stow.
# stow симлинкует листьями внутри существующих real-каталогов, поэтому проверяем
# верхний уровень модуля + листья внутри контейнеров (.config, .local и т.п.).
backup_conflicts() {
  local mod="$1" child grand rel grel tgt gtgt
  for child in "$DOTFILES_DIR/$mod"/* "$DOTFILES_DIR/$mod"/.[!.]*; do
    [ -e "$child" ] || continue
    rel="${child#"$DOTFILES_DIR/$mod"/}"
    tgt="$HOME/$rel"
    if [ -d "$child" ] && [ -d "$tgt" ] && [ ! -L "$tgt" ]; then
      for grand in "$child"/* "$child"/.[!.]*; do
        [ -e "$grand" ] || continue
        grel="${grand#"$child"/}"
        gtgt="$HOME/$rel/$grel"
        if [ -e "$gtgt" ] && [ ! -L "$gtgt" ]; then
          mv "$gtgt" "$gtgt.bak"; echo "backup: $gtgt -> $gtgt.bak"
        fi
      done
    elif [ -e "$tgt" ] && [ ! -L "$tgt" ]; then
      mv "$tgt" "$tgt.bak"; echo "backup: $tgt -> $tgt.bak"
    fi
  done
}
for mod in "${MODULES[@]}"; do backup_conflicts "$mod"; done

# 6. stow всех модулей
for mod in "${MODULES[@]}"; do
  stow -d "$DOTFILES_DIR" -t "$HOME" "$mod"
done

# 7. Симлинки glyph: ~/.config/<item> -> ~/.local/share/glyph/config/<item>
for item in "${GLYPH_LINKS[@]}"; do
  if [ -e "$HOME/.config/$item" ] && [ ! -L "$HOME/.config/$item" ]; then
    mv "$HOME/.config/$item" "$HOME/.config/$item.bak"
  fi
  ln -sfn "$HOME/.local/share/glyph/config/$item" "$HOME/.config/$item"
done

# 8. chmod +x для текстовых скриптов (shebang) в ~/.local/bin
if [ -d "$HOME/.local/bin" ]; then
  for f in "$HOME/.local/bin"/*; do
    [ -e "$f" ] || continue
    if head -c 2 "$f" 2>/dev/null | grep -q '#!'; then
      chmod +x "$f"
    fi
  done
fi

# 9. dconf-настройки
if [ -f "$DOTFILES_DIR/dconf-settings.ini" ] && command -v dconf >/dev/null 2>&1; then
  dconf load / < "$DOTFILES_DIR/dconf-settings.ini"
  echo "dconf: применён dconf-settings.ini"
fi

echo "install.sh: готово. Ручной чеклист — README.md"
