const MAX_PLAY_COUNT = 4_294_967_295;

export function parsePlayCount(value: string): number | null {
  const text = value.trim();
  if (!/^[1-9]\d*$/.test(text)) {
    return null;
  }

  const count = Number(text);
  if (!Number.isSafeInteger(count) || count > MAX_PLAY_COUNT) {
    return null;
  }

  return count;
}
