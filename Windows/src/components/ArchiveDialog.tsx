import { useEffect, useState } from "react";
import { archiveMessages } from "../api";
import type { ArchiveMessage, ArchiveSummary } from "../types";
import { hideArchive } from "../lib/archives";
import { dayLabel, shortTime } from "../lib/format";

interface Props {
  archive: ArchiveSummary;
  /** 归档被移除后通知父组件刷新列表。 */
  onHidden: () => void;
  onClose: () => void;
}

function errorText(cause: unknown): string {
  if (typeof cause === "string") return cause;
  if (cause instanceof Error) return cause.message;
  try {
    return JSON.stringify(cause);
  } catch {
    return String(cause);
  }
}

function stamp(at: number): string {
  if (!at) return "";
  return `${dayLabel(at)} ${shortTime(at)}`;
}

export default function ArchiveDialog({ archive, onHidden, onClose }: Props) {
  const [messages, setMessages] = useState<ArchiveMessage[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);

  useEffect(() => {
    let alive = true;
    archiveMessages(archive.home, archive.id)
      .then((rows) => {
        if (alive) setMessages(rows);
      })
      .catch((cause) => {
        if (alive) setError(errorText(cause));
      });
    return () => {
      alive = false;
    };
  }, [archive.home, archive.id]);

  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [onClose]);

  const remove = () => {
    hideArchive(archive);
    onHidden();
    onClose();
  };

  return (
    <div className="overlay" role="presentation" onMouseDown={onClose}>
      <section
        className="sheet archive-sheet"
        role="dialog"
        aria-modal="true"
        aria-label={`${archive.name} 的归档记录`}
        onMouseDown={(event) => event.stopPropagation()}
      >
        <header className="sheet-header">
          <div>
            <h1>{archive.name}</h1>
            <p className="archive-subtitle">只读聊天记录 · {archive.location}</p>
          </div>
          <button type="button" className="sheet-done" onClick={onClose}>
            完成
          </button>
        </header>

        <div className="archive-body">
          {error ? (
            <p className="form-error">{error}</p>
          ) : messages === null ? (
            <p className="setup-muted">正在读取记录…</p>
          ) : messages.length === 0 ? (
            <p className="setup-muted">还没有消息。</p>
          ) : (
            messages.map((message) => (
              <article
                className="archive-message"
                key={`${message.outgoing ? "out" : "in"}-${message.id}`}
              >
                <header>
                  <span>
                    {message.sender} → {message.recipient}
                  </span>
                  <time>{stamp(message.at)}</time>
                </header>
                {message.body && <p>{message.body}</p>}
                {message.attachments.length > 0 && (
                  <p className="archive-files">
                    附件：{message.attachments.map((file) => file.name).join("、")}
                  </p>
                )}
              </article>
            ))
          )}
        </div>

        <footer className="archive-footer">
          {confirming ? (
            <div className="archive-confirm">
              <p>
                只会从本机列表移除，引擎数据库中的聊天记录仍会保留；独立工作区可以在「工作区」里删除。
              </p>
              <div className="overview-actions">
                <button type="button" className="session-action danger" onClick={remove}>
                  确认移除
                </button>
                <button
                  type="button"
                  className="session-action"
                  onClick={() => setConfirming(false)}
                >
                  取消
                </button>
              </div>
            </div>
          ) : (
            <button
              type="button"
              className="session-action"
              disabled={messages === null}
              onClick={() => setConfirming(true)}
            >
              移除归档…
            </button>
          )}
        </footer>
      </section>
    </div>
  );
}
