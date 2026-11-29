import type { ArchiveSummary } from "../types";

/** 从本机列表隐藏过的归档；只存在 WebView 的 localStorage，不改引擎数据库。 */
const STORAGE_KEY = "rn.hiddenArchives.v1";

export function archiveKey(archive: Pick<ArchiveSummary, "home" | "id">): string {
  return `${archive.home ?? "primary"}\u0000${archive.id}`;
}

export function readHiddenArchives(): Set<string> {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    const values: unknown = raw ? JSON.parse(raw) : [];
    return new Set(
      Array.isArray(values)
        ? values.filter((value): value is string => typeof value === "string")
        : [],
    );
  } catch {
    return new Set();
  }
}

export function hideArchive(archive: Pick<ArchiveSummary, "home" | "id">): void {
  const hidden = readHiddenArchives();
  hidden.add(archiveKey(archive));
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify([...hidden]));
  } catch {
    // 隐私模式或配额异常时忽略；列表会在重新打开后恢复。
  }
}
