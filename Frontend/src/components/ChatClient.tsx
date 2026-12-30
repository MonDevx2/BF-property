'use client';

import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import Link from 'next/link';
import {
  ArrowLeft,
  Check,
  CheckCheck,
  ExternalLink,
  MessageCircle,
  Send,
} from 'lucide-react';
import type {
  ApiResponse,
  ChatMessage,
  ChatRoomSummary,
  ChatRoomsListResponse,
} from '@/lib/types';
import { useApp } from './AppShell';
import { apiProxy } from '@/lib/api-client';
import { getPublicApiBase, resolveImageUrl } from '@/lib/property-helpers';
import styles from './ChatClient.module.css';

interface ChatClientProps {
  initialRooms: ChatRoomsListResponse;
  initialRoomId?: string;
}

export function ChatClient({ initialRooms, initialRoomId }: ChatClientProps) {
  const { user, dict, formatMoney, refreshChatsCount, toast } = useApp();
  const [rooms, setRooms] = useState<ChatRoomSummary[]>(initialRooms.rooms);
  const [filter, setFilter] = useState<'all' | 'buyer' | 'seller'>('all');
  const [activeRoomId, setActiveRoomId] = useState<string | null>(
    initialRoomId && initialRooms.rooms.some((r) => r.id === initialRoomId)
      ? initialRoomId
      : initialRooms.rooms[0]?.id ?? null
  );
  const [mobileShowPane, setMobileShowPane] = useState<boolean>(Boolean(initialRoomId));
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [loadingMsgs, setLoadingMsgs] = useState(false);
  const [draft, setDraft] = useState('');
  const [sending, setSending] = useState(false);
  const [wsConnected, setWsConnected] = useState(false);
  const [typingByRoom, setTypingByRoom] = useState<Record<string, boolean>>({});

  const wsRef = useRef<WebSocket | null>(null);
  const activeRoomRef = useRef<string | null>(activeRoomId);
  const messagesEndRef = useRef<HTMLDivElement | null>(null);
  const typingTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const reconnectTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const heartbeatRef = useRef<ReturnType<typeof setInterval> | null>(null);
  const backoffRef = useRef(1000);
  const unmountedRef = useRef(false);

  useEffect(() => {
    activeRoomRef.current = activeRoomId;
  }, [activeRoomId]);

  const activeRoom = useMemo(
    () => rooms.find((r) => r.id === activeRoomId) ?? null,
    [rooms, activeRoomId]
  );

  const visibleRooms = useMemo(() => {
    if (filter === 'all') return rooms;
    // Filter by counterpart role: if user views as "buyer" tab, counterpart is seller.
    return rooms.filter((r) =>
      filter === 'buyer' ? r.counterpart_role === 'seller' : r.counterpart_role === 'buyer'
    );
  }, [rooms, filter]);

  const scrollToBottom = useCallback(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth', block: 'end' });
  }, []);

  const markRoomRead = useCallback(
    async (roomId: string) => {
      if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
        wsRef.current.send(JSON.stringify({ type: 'mark_read', room_id: roomId }));
      } else {
        await apiProxy(`chat/rooms/${roomId}/read`, { method: 'POST' }).catch(() => undefined);
      }
      setRooms((prev) => prev.map((r) => (r.id === roomId ? { ...r, unread_count: 0 } : r)));
      void refreshChatsCount();
    },
    [refreshChatsCount]
  );

  const loadMessages = useCallback(
    async (roomId: string) => {
      setLoadingMsgs(true);
      try {
        const res = await apiProxy<ApiResponse<ChatMessage[]>>(
          `chat/rooms/${roomId}/messages?limit=100`
        );
        setMessages(res.data ?? []);
        await markRoomRead(roomId);
      } catch {
        setMessages([]);
      } finally {
        setLoadingMsgs(false);
        setTimeout(scrollToBottom, 60);
      }
    },
    [markRoomRead, scrollToBottom]
  );

  useEffect(() => {
    if (activeRoomId) {
      void loadMessages(activeRoomId);
    } else {
      setMessages([]);
    }
  }, [activeRoomId, loadMessages]);

  const reloadRooms = useCallback(async () => {
    try {
      const res = await apiProxy<ApiResponse<ChatRoomsListResponse>>('chat/rooms');
      if (res?.data?.rooms) {
        setRooms(res.data.rooms);
      }
    } catch {
      // silent
    }
  }, []);

  // Connect WebSocket with single-use ticket and exponential backoff reconnect
  useEffect(() => {
    if (!user) return;
    unmountedRef.current = false;

    const connect = async () => {
      if (unmountedRef.current) return;
      try {
        const ticketRes = await apiProxy<ApiResponse<{ ticket: string }>>('chat/ws-ticket', {
          method: 'POST',
        });
        const ticket = ticketRes?.data?.ticket;
        if (!ticket || unmountedRef.current) return;

        const wsBase = getPublicApiBase().replace(/^http/, 'ws');
        const ws = new WebSocket(`${wsBase}/api/v1/chat/ws?ticket=${encodeURIComponent(ticket)}`);
        wsRef.current = ws;

        ws.onopen = () => {
          if (unmountedRef.current) {
            ws.close();
            return;
          }
          setWsConnected(true);
          backoffRef.current = 1000;
          if (heartbeatRef.current) clearInterval(heartbeatRef.current);
          heartbeatRef.current = setInterval(() => {
            if (ws.readyState === WebSocket.OPEN) {
              ws.send(JSON.stringify({ type: 'ping' }));
            }
          }, 25_000);
        };

        ws.onmessage = (ev) => {
          try {
            const payload = JSON.parse(String(ev.data)) as {
              type: string;
              room_id?: string;
              message?: ChatMessage;
              user_id?: string;
              reader_id?: string;
              read_at?: string;
              is_typing?: boolean;
              online?: boolean;
            };

            if (payload.type === 'message' && payload.message && payload.room_id) {
              const incoming = payload.message;
              const rId = payload.room_id;
              const isCurrent = activeRoomRef.current === rId;
              const fromOther = incoming.sender_id !== user.id;

              if (isCurrent) {
                setMessages((prev) =>
                  prev.some((m) => m.id === incoming.id) ? prev : [...prev, incoming]
                );
                setTimeout(scrollToBottom, 50);
                if (fromOther) {
                  void markRoomRead(rId);
                }
              }

              setRooms((prev) => {
                const exists = prev.some((r) => r.id === rId);
                if (!exists) {
                  void reloadRooms();
                  return prev;
                }
                const updated = prev.map((r) =>
                  r.id === rId
                    ? {
                        ...r,
                        last_message_preview: incoming.body.slice(0, 120),
                        last_message_at: incoming.created_at,
                        unread_count:
                          !isCurrent && fromOther ? r.unread_count + 1 : isCurrent ? 0 : r.unread_count,
                      }
                    : r
                );
                return [...updated].sort(
                  (a, b) =>
                    new Date(b.last_message_at).getTime() - new Date(a.last_message_at).getTime()
                );
              });
              setTypingByRoom((prev) => ({ ...prev, [rId]: false }));
              void refreshChatsCount();
            } else if (payload.type === 'typing' && payload.room_id) {
              const rId = payload.room_id;
              setTypingByRoom((prev) => ({ ...prev, [rId]: Boolean(payload.is_typing) }));
            } else if (payload.type === 'read' && payload.room_id && payload.read_at) {
              const rId = payload.room_id;
              const readAt = payload.read_at;
              if (activeRoomRef.current === rId && payload.reader_id !== user.id) {
                setMessages((prev) =>
                  prev.map((m) =>
                    m.sender_id === user.id && !m.read_at ? { ...m, read_at: readAt } : m
                  )
                );
              }
            } else if (payload.type === 'presence' && payload.user_id) {
              setRooms((prev) =>
                prev.map((r) =>
                  r.counterpart_id === payload.user_id
                    ? { ...r, counterpart_online: Boolean(payload.online) }
                    : r
                )
              );
            }
          } catch {
            // ignore malformed frames
          }
        };

        ws.onclose = () => {
          setWsConnected(false);
          if (heartbeatRef.current) {
            clearInterval(heartbeatRef.current);
            heartbeatRef.current = null;
          }
          if (!unmountedRef.current) {
            const delay = backoffRef.current;
            backoffRef.current = Math.min(delay * 2, 15_000);
            reconnectTimerRef.current = setTimeout(() => {
              void connect();
            }, delay);
          }
        };
      } catch {
        setWsConnected(false);
        if (!unmountedRef.current) {
          const delay = backoffRef.current;
          backoffRef.current = Math.min(delay * 2, 15_000);
          reconnectTimerRef.current = setTimeout(() => {
            void connect();
          }, delay);
        }
      }
    };

    void connect();

    return () => {
      unmountedRef.current = true;
      if (reconnectTimerRef.current) clearTimeout(reconnectTimerRef.current);
      if (heartbeatRef.current) clearInterval(heartbeatRef.current);
      if (typingTimerRef.current) clearTimeout(typingTimerRef.current);
      wsRef.current?.close();
      wsRef.current = null;
    };
  }, [user, markRoomRead, refreshChatsCount, reloadRooms, scrollToBottom]);

  const handleDraftChange = (val: string) => {
    setDraft(val);
    if (!activeRoomId || !wsRef.current || wsRef.current.readyState !== WebSocket.OPEN) return;
    wsRef.current.send(
      JSON.stringify({ type: 'typing', room_id: activeRoomId, is_typing: val.length > 0 })
    );
    if (typingTimerRef.current) clearTimeout(typingTimerRef.current);
    typingTimerRef.current = setTimeout(() => {
      if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN && activeRoomRef.current) {
        wsRef.current.send(
          JSON.stringify({
            type: 'typing',
            room_id: activeRoomRef.current,
            is_typing: false,
          })
        );
      }
    }, 2000);
  };

  const handleSend = async (e: React.FormEvent) => {
    e.preventDefault();
    const text = draft.trim();
    if (!text || !activeRoomId || sending) return;

    setSending(true);
    setDraft('');
    try {
      if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
        wsRef.current.send(
          JSON.stringify({ type: 'send_message', room_id: activeRoomId, body: text })
        );
        wsRef.current.send(
          JSON.stringify({ type: 'typing', room_id: activeRoomId, is_typing: false })
        );
      } else {
        const res = await apiProxy<ApiResponse<ChatMessage>>(
          `chat/rooms/${activeRoomId}/messages`,
          {
            method: 'POST',
            body: JSON.stringify({ body: text }),
          }
        );
        if (res.data) {
          setMessages((prev) =>
            prev.some((m) => m.id === res.data.id) ? prev : [...prev, res.data]
          );
          setRooms((prev) =>
            prev.map((r) =>
              r.id === activeRoomId
                ? {
                    ...r,
                    last_message_preview: res.data.body.slice(0, 120),
                    last_message_at: res.data.created_at,
                  }
                : r
            )
          );
          setTimeout(scrollToBottom, 50);
        }
      }
    } catch {
      setDraft(text);
      toast(dict.chatStartError, 'error');
    } finally {
      setSending(false);
    }
  };

  const openRoom = (id: string) => {
    setActiveRoomId(id);
    setMobileShowPane(true);
  };

  const isTyping = activeRoomId ? Boolean(typingByRoom[activeRoomId]) : false;

  return (
    <div className={styles.shell}>
      <aside className={`card ${styles.sidebar} ${mobileShowPane ? styles.hideMobile : ''}`}>
        <div className={styles.sideHeader}>
          <div className={styles.sideTopRow}>
            <strong style={{ fontSize: '1rem' }}>{dict.chatTitle}</strong>
            <span className={`${styles.statusPill} ${wsConnected ? styles.statusLive : ''}`}>
              <span className={styles.statusDot} />
              <span>{wsConnected ? dict.chatConnected : dict.chatReconnecting}</span>
            </span>
          </div>
          <div className={styles.tabs}>
            <button
              type="button"
              className={`${styles.tabBtn} ${filter === 'all' ? styles.tabActive : ''}`}
              onClick={() => setFilter('all')}
            >
              {dict.chatAll}
            </button>
            <button
              type="button"
              className={`${styles.tabBtn} ${filter === 'buyer' ? styles.tabActive : ''}`}
              onClick={() => setFilter('buyer')}
            >
              {dict.chatRoleBuyer}
            </button>
            <button
              type="button"
              className={`${styles.tabBtn} ${filter === 'seller' ? styles.tabActive : ''}`}
              onClick={() => setFilter('seller')}
            >
              {dict.chatRoleSeller}
            </button>
          </div>
        </div>

        <div className={styles.roomList}>
          {visibleRooms.length === 0 ? (
            <div className={styles.placeholder}>
              <div>
                <MessageCircle size={32} style={{ opacity: 0.4, marginBottom: '0.5rem' }} />
                <p style={{ margin: 0, fontSize: '0.9rem' }}>{dict.chatEmpty}</p>
              </div>
            </div>
          ) : (
            visibleRooms.map((r) => (
              <button
                key={r.id}
                type="button"
                className={`${styles.roomItem} ${r.id === activeRoomId ? styles.roomActive : ''}`}
                onClick={() => openRoom(r.id)}
              >
                <div className={styles.thumbWrap}>
                  <img
                    src={resolveImageUrl(r.property_image)}
                    alt={r.property_name}
                    className={styles.thumb}
                  />
                  <span
                    className={`${styles.presenceDot} ${r.counterpart_online ? styles.presenceOnline : ''}`}
                    title={r.counterpart_online ? dict.chatOnline : dict.chatOffline}
                  />
                </div>
                <div className={styles.roomMeta}>
                  <div className={styles.roomNameRow}>
                    <span className={styles.roomPerson}>{r.counterpart_name}</span>
                    <span className={styles.roleTag}>
                      {r.counterpart_role === 'seller' ? dict.chatRoleSeller : dict.chatRoleBuyer}
                    </span>
                  </div>
                  <div className={styles.roomProp}>{r.property_name}</div>
                  <div className={styles.roomPreviewRow}>
                    <span className={styles.roomPreview}>
                      {typingByRoom[r.id] ? dict.chatTyping : r.last_message_preview || '—'}
                    </span>
                    {r.unread_count > 0 ? (
                      <span className={styles.unreadBadge}>
                        {r.unread_count > 99 ? '99+' : r.unread_count}
                      </span>
                    ) : null}
                  </div>
                </div>
              </button>
            ))
          )}
        </div>
      </aside>

      <section className={`card ${styles.pane} ${!mobileShowPane ? styles.hideMobile : ''}`}>
        {!activeRoom ? (
          <div className={styles.placeholder}>
            <div>
              <MessageCircle size={38} style={{ opacity: 0.35, marginBottom: '0.6rem' }} />
              <p style={{ margin: 0 }}>{dict.chatSelectRoom}</p>
            </div>
          </div>
        ) : (
          <>
            <div className={styles.paneHeader}>
              <div className={styles.paneTitleWrap}>
                <button
                  type="button"
                  className={`btn btn-ghost btn-sm ${styles.backBtn}`}
                  aria-label="Back"
                  onClick={() => setMobileShowPane(false)}
                >
                  <ArrowLeft size={16} />
                </button>
                <div className={styles.thumbWrap}>
                  <img
                    src={resolveImageUrl(activeRoom.property_image)}
                    alt={activeRoom.property_name}
                    className={styles.thumb}
                    style={{ width: 40, height: 40 }}
                  />
                  <span
                    className={`${styles.presenceDot} ${activeRoom.counterpart_online ? styles.presenceOnline : ''}`}
                  />
                </div>
                <div style={{ minWidth: 0 }}>
                  <div style={{ fontWeight: 700 }}>{activeRoom.counterpart_name}</div>
                  <div style={{ fontSize: '0.76rem', color: activeRoom.counterpart_online ? '#059669' : 'var(--text-muted)' }}>
                    {activeRoom.counterpart_online ? dict.chatOnline : dict.chatOffline} ·{' '}
                    {activeRoom.counterpart_role === 'seller' ? dict.chatRoleSeller : dict.chatRoleBuyer}
                  </div>
                </div>
              </div>
              <Link href={`/properties/${activeRoom.property_slug}`} className={styles.propCardLink}>
                <span>
                  {activeRoom.property_name} ({formatMoney(activeRoom.property_price)})
                </span>
                <ExternalLink size={13} />
              </Link>
            </div>

            <div className={styles.messages}>
              {loadingMsgs ? (
                <div className={styles.placeholder}>{dict.loading}</div>
              ) : (
                messages.map((m) => {
                  const mine = m.sender_id === user?.id;
                  return (
                    <div
                      key={m.id}
                      className={`${styles.msgRow} ${mine ? styles.msgMine : styles.msgOther}`}
                    >
                      <div className={`${styles.bubble} ${mine ? styles.bubbleMine : styles.bubbleOther}`}>
                        {m.body}
                      </div>
                      <span className={styles.msgMeta}>
                        {new Date(m.created_at).toLocaleTimeString([], {
                          hour: '2-digit',
                          minute: '2-digit',
                        })}
                        {mine ? (
                          m.read_at ? (
                            <span title={dict.chatRead} style={{ display: 'inline-flex', color: '#0d9488' }}>
                              <CheckCheck size={13} />
                            </span>
                          ) : (
                            <span title={dict.chatSent} style={{ display: 'inline-flex' }}>
                              <Check size={13} />
                            </span>
                          )
                        ) : null}
                      </span>
                    </div>
                  );
                })
              )}
              <div ref={messagesEndRef} />
            </div>

            {isTyping ? <div className={styles.typingBar}>{dict.chatTyping}</div> : null}

            <form className={styles.composer} onSubmit={handleSend}>
              <input
                type="text"
                className={`input ${styles.input}`}
                maxLength={2000}
                value={draft}
                onChange={(e) => handleDraftChange(e.target.value)}
                placeholder={dict.chatPlaceholder}
                aria-label={dict.chatPlaceholder}
              />
              <button
                type="submit"
                className="btn btn-primary btn-sm"
                disabled={sending || !draft.trim()}
              >
                <Send size={15} />
                <span>{dict.chatSend}</span>
              </button>
            </form>
          </>
        )}
      </section>
    </div>
  );
}
