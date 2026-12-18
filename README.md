# dotfiles

Личные конфиги CachyOS + Hyprland (GNU Stow, 9 модулей).

## Развёртывание на чистом CachyOS

```bash
git clone <repo-url> ~/dotfiles
cd ~/dotfiles
./install.sh
```

install.sh: pacman-базa (git+stow) → pkglist.txt → AUR (paru/yay) → бэкап
конфликтов в *.bak → stow 9 модулей → симлинки glyph (hypr/kitty/qtengine) →
chmod +x скриптов → dconf load.

## Чеклист ручного восстановления после install.sh

- [ ] SSH-ключи (`~/.ssh` — намеренно вне репозитория)
- [ ] Профиль Clash Verge Rev (конфиг/подписка — вне репозитория)
- [ ] Сессии Telegram и браузеров (войти заново)
- [ ] `~/.config/opencode/opencode.json` и `service.json` — были исключены
      (содержали apiKey/password); восстановить вручную из secrets-хранилища
- [ ] `~/.config/deepseek/env` — исключён (DEEPSEEK_API_KEY); живёт только в ~/.config
- [ ] Бинарники из `local_binaries.txt` (agy, node, uv, rtk, telega и др.) —
      установить/скомпилировать отдельно, в репозитории их нет
- [ ] Обои: `~/Pictures/Wallpapers` (stow-модуль wallpapers)
