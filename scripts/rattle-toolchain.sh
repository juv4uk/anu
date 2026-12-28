#!/usr/bin/env bash

# Resolve the pinned Rattle compiler and library for optional local scripts.
anu_rattle_toolchain() {
  local root=$1
  local revision=c735baaf8030a3118e87fad207e5935c9be24013
  local release=rattle-c735baaf8
  local expected=f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
  local source=${RATTLE_SOURCE:-$root/rattle-source}
  local cache=${XDG_CACHE_HOME:-$HOME/.cache}/anu-rattle-$revision
  local download archive remote
  local requested_compiler=${RATTLE_COMPILER:-}
  local requested_library=${RATTLE_LIBRARY:-}

  if [ -n "$requested_compiler" ] && [ -z "$requested_library" ] || \
    [ -z "$requested_compiler" ] && [ -n "$requested_library" ]; then
    printf 'Set both RATTLE_COMPILER and RATTLE_LIBRARY, or set neither.\n' >&2
    return 2
  fi

  if ! git -C "$source" rev-parse --git-dir >/dev/null 2>&1; then
    printf 'Pinned anu-rattle source checkout not found: %s\n' "$source" >&2
    return 1
  fi
  if ! git -C "$source" cat-file -e "$revision^{commit}" 2>/dev/null; then
    printf 'Pinned anu-rattle commit is missing from %s: %s\n' "$source" "$revision" >&2
    return 1
  fi
  remote=$(git -C "$source" remote get-url origin 2>/dev/null || true)
  case "$remote" in
    https://github.com/juv4uk/anu-rattle|https://github.com/juv4uk/anu-rattle.git|git@github.com:juv4uk/anu-rattle.git|ssh://git@github.com/juv4uk/anu-rattle.git) ;;
    *)
      printf 'RATTLE_SOURCE origin must be juv4uk/anu-rattle; found: %s\n' "${remote:-none}" >&2
      return 1
      ;;
  esac

  mkdir -p "$cache"
  if [ ! -f "$cache/rattle" ]; then
    download=$(mktemp "$cache/rattle.XXXXXX")
    if ! curl -fsSL "https://github.com/juv4uk/anu-rattle/releases/download/$release/rattle" -o "$download"; then
      rm -f "$download"
      return 1
    fi
    if ! printf '%s  %s\n' "$expected" "$download" | sha256sum --check --strict >&2; then
      rm -f "$download"
      return 1
    fi
    chmod +x "$download"
    mv "$download" "$cache/rattle"
  fi
  if ! printf '%s  %s\n' "$expected" "$cache/rattle" | sha256sum --check --strict >&2; then
    return 1
  fi
  chmod +x "$cache/rattle"

  if [ -f "$source/rattle/build/rattle" ]; then
    if ! printf '%s  %s\n' "$expected" "$source/rattle/build/rattle" | sha256sum --check --strict >&2; then
      printf 'Existing Rattle compiler does not match the pinned anu-rattle release; leaving it unchanged.\n' >&2
      return 1
    fi
  else
    mkdir -p "$source/rattle/build"
    cp "$cache/rattle" "$source/rattle/build/rattle"
  fi
  chmod +x "$source/rattle/build/rattle"

  if [ ! -f "$cache/source/rattle/library/core/src/lib.rt" ] || \
    [ ! -f "$cache/source/rattle/library/std/src/lib.rt" ]; then
    archive=$(mktemp "$cache/source.XXXXXX")
    if ! git -C "$source" archive --format=tar --output="$archive" "$revision" rattle/library; then
      rm -f "$archive"
      return 1
    fi
    mkdir -p "$cache/source"
    if ! tar -xf "$archive" -C "$cache/source"; then
      rm -f "$archive"
      return 1
    fi
    rm -f "$archive"
  fi

  if [ -n "$requested_compiler" ]; then
    if ! printf '%s  %s\n' "$expected" "$requested_compiler" | sha256sum --check --strict >&2; then
      return 1
    fi
  else
    requested_compiler=$cache/rattle
  fi
  if [ -n "$requested_library" ]; then
    if [ ! -d "$requested_library" ] || ! diff -qr "$cache/source/rattle/library" "$requested_library" >/dev/null; then
      printf 'RATTLE_LIBRARY does not match the pinned anu-rattle source; leaving it unchanged.\n' >&2
      return 1
    fi
  else
    requested_library=$cache/source/rattle/library
  fi

  RATTLE_COMPILER=$requested_compiler
  RATTLE_LIBRARY=$requested_library
  RATTLE_SOURCE=$source
  export RATTLE_COMPILER RATTLE_LIBRARY RATTLE_SOURCE
}