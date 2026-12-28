function stop --description 'Жёсткий сброс сеанса к минимуму RAM: clean-boot --apply (dry-run по --dry-run) + RAM/VRAM до/после'
    if not command -q clean-boot
        echo "stop: clean-boot не найден в PATH (~/.local/bin/clean-boot)" >&2
        return 1
    end

    set -l dry_run 0
    for a in $argv
        if test "$a" = "--dry-run" -o "$a" = "-n"
            set dry_run 1
        end
    end

    echo "== RAM/VRAM до =="
    free -h
    if command -q nvidia-smi
        nvidia-smi --query-gpu=memory.used,memory.total --format=csv,noheader,nounits -i 0
    end
    set -l avail_before (awk '/MemAvailable/{printf "%.2f", $2/1048576}' /proc/meminfo)
    set -l used_before (awk '/MemTotal/{t=$2}/MemAvailable/{a=$2}END{printf "%.2f", (t-a)/1048576}' /proc/meminfo)
    echo "avail до: $avail_before GiB | used до: $used_before GiB"

    if test $dry_run -eq 1
        command clean-boot --dry-run $argv
    else
        command clean-boot --apply $argv
    end
    set -l rc $status

    echo "== RAM/VRAM после =="
    free -h
    if command -q nvidia-smi
        nvidia-smi --query-gpu=memory.used,memory.total --format=csv,noheader,nounits -i 0
    end
    set -l avail_after (awk '/MemAvailable/{printf "%.2f", $2/1048576}' /proc/meminfo)
    set -l used_after (awk '/MemTotal/{t=$2}/MemAvailable/{a=$2}END{printf "%.2f", (t-a)/1048576}' /proc/meminfo)
    echo "avail после: $avail_after GiB | used после: $used_after GiB"
    return $rc
end
