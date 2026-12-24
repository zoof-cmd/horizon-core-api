# Tokenize the ctl response, keeping nested objects together and quoted text
# opaque. Output one compact JSON record per direct array member.
hca_records() {
    local key="$1" token prev='' depth=0 record='' state=key
    while IFS= read -r token; do
        case "$state" in
            key) if [[ "$prev" == "\"$key\"" && "$token" == : ]]; then state=array; fi; prev="$token" ;;
            array) [[ "$token" == '[' ]] || return 1; state=items ;;
            items)
                if (( depth == 0 )); then
                    case "$token" in
                        ']') return 0 ;;
                        ',') continue ;;
                    esac
                fi
                case "$token" in
                    '{'|'[') ((++depth)) ;;
                    '}'|']') depth=$((depth-1)) ;;
                esac
                record+="$token"
                if (( depth == 0 )); then printf '%s\n' "$record"; record=''; fi ;;
        esac
    done < <(grep -oE '"([^"\\]|\\.)*"|[^][{}:,"[:space:]]+|[][{}:,]' )
    return 1
}

hca_launch_pid() {
    local pid
    pid="$(tr -d '[:space:]' < "$t/launch.json" | sed -nE 's/.*"launch":\{[^}]*"pid":([0-9]+)[,}].*/\1/p')"
    [[ "$pid" =~ ^[1-9][0-9]*$ ]] || return 1
    echo "$pid"
}

hca_diamond() {
    local widgets row bounds='"bounds":\[(-?[0-9]+),(-?[0-9]+),'
    widgets="$(hca_records widgets)" || return 1
    while IFS= read -r row; do
        [[ "$row" == *'"kind":"slot"'* && "$row" =~ '"stack":{'[^}]*'"item":"minecraft:diamond"' && "$row" =~ $bounds ]] || continue
        echo "$((BASH_REMATCH[1]+8)) $((BASH_REMATCH[2]+8))"
        return 0
    done <<< "$widgets"
    return 1
}

# Fixed-point positions for nearby mobs; compare Manhattan distance in the
# horizontal plane against the interaction target (169.5,164.5).
hca_entity() {
    local rows row id health x z dx dz d best='' selected='' mode="$1"
    local pos='"pos":\[(-?[0-9]+([.][0-9]+)?),[^,]+,(-?[0-9]+([.][0-9]+)?)\]'
    rows="$(hca_records entities)" || return 1
    while IFS= read -r row; do
        [[ -n "$row" ]] || continue
        [[ "$row" =~ '"id":'([0-9]+)[,}] ]] || return 1
        id="${BASH_REMATCH[1]}"
        if [[ "$mode" == absent ]]; then [[ "$id" != "$2" ]] || return 1; continue; fi
        [[ "$row" =~ '"health":'([0-9]+([.][0-9]+)?)[,}] ]] || continue
        health="${BASH_REMATCH[1]}"
        [[ "$health" =~ [1-9] ]] || continue
        if [[ "$mode" == first ]]; then echo "$id"; return 0; fi
        [[ "$row" =~ $pos ]] || return 1
        x="${BASH_REMATCH[1]}" z="${BASH_REMATCH[3]}"
        case "$mode" in
            moved|restored)
                [[ "$mode" == moved || "$health" =~ ^30([.]0+)?$ ]] || continue
                [[ "$x" =~ ^172[.]0*[1-9] || ${x%%.*} -gt 172 ]] && return 0 ;;
            stationary) [[ "$x" =~ ^169[.](5|40*[1-9]) ]] && return 0 ;;
            nearest)
                printf -v x '%.0f' "${x}e12"
                printf -v z '%.0f' "${z}e12"
                dx=$((x-169500000000000)) dz=$((z-164500000000000))
                d=$(( ${dx#-} + ${dz#-} ))
                if [[ -z "$best" || "$d" -lt "$best" ]]; then best="$d"; selected="$id"; fi ;;
        esac
    done <<< "$rows"
    if [[ "$mode" == absent ]]; then return 0; fi
    [[ -n "$selected" ]] || return 1
    echo "$selected"
}

hca_cow_menu() {
    local screen title
    screen="$("$ctl" screen)" || return 1
    grep -Eq '"screen"[[:space:]]*:[[:space:]]*"[^"]+"' <<< "$screen" || return 1
    if grep -Eq '"screen"[[:space:]]*:[[:space:]]*"playing"' <<< "$screen"; then return 1; fi
    title="$(hca_records title <<< "$screen" | sed -nE 's/.*"text":"([^"]*)".*/\1/p' | tr -d '\n')" || return 1
    [[ "$title" == "Cow #$1" ]]
}
