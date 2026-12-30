'use client';

import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import Link from 'next/link';
import {
  ArrowLeft,
  Ban,
  Bell,
  BellOff,
  Calendar,
  Check,
  CheckCheck,
  ExternalLink,
  Flag,
  Image as ImageIcon,
  MapPin,
  MessageCircle,
  Search,
  Send,
  UserPlus,
  X,
} from 'lucide-react';
import type {
  ApiResponse,
  ChatMessage,
  ChatRoomSummary,
  ChatRoomsListResponse,
  PushSubscriptionItem,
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
  const [uploading, setUploading] = useState(false);
  const [wsConnected, setWsConnected] = useState(false);
  const [typingByRoom, setTypingByRoom] = useState<Record<string, boolean>>({});

  // v2.3 search, push alerts, modals & lightbox
  const [searchOpen, setSearchOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [lightboxUrl, setLightboxUrl] = useState<string | null>(null);
  const [locationOpen, setLocationOpen] = useState(false);
  const [locLat, setLocLat] = useState('13.7367');
  const [locLng, setLocLng] = useState('100.5608');
  const [locLabel, setLocLabel] = useState('');
  const [viewingOpen, setViewingOpen] = useState(false);
  const [viewDate, setViewDate] = useState('2027-01-15');
  const [viewTime, setViewTime] = useState('10:00 - 11:00');
  const [viewNote, setViewNote] = useState('');
  const [reportOpen, setReportOpen] = useState(false);
  const [reportReason, setReportReason] = useState('spam');
  const [reportDetails, setReportDetails] = useState('');
  const [pushDeviceId, setPushDeviceId] = useState<string | null>(null);
  const [pushBusy, setPushBusy] = useState(false);

  const wsRef = useRef<WebSocket | null>(null);
  const activeRoomRef = useRef<string | null>(activeRoomId);
  const messagesEndRef = useRef<HTMLDivElement | null>(null);
  const typingTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const reconnectTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const heartbeatRef = useRef<ReturnType<typeof setInterval> | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);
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
    return rooms.filter((r) =>
      filter === 'buyer' ? r.counterpart_role === 'seller' : r.counterpart_role === 'buyer'
    );
  }, [rooms, filter]);

  const isBlocked = Boolean(activeRoom?.is_blocked_by_me || activeRoom?.is_blocked_by_counterpart);

  const scrollToBottom = useCallback(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth', block: 'end' });
  }, []);

  // Load existing web push subscription state
  useEffect(() => {
    if (!user) return;
    apiProxy<ApiResponse<PushSubscriptionItem[]>>('notifications/devices')
      .then((res) => {
        const webDev = (res?.data ?? []).find((d) => d.platform === 'web' && d.enabled);
        setPushDeviceId(webDev?.id ?? null);
      })
      .catch(() => undefined);
  }, [user]);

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
    async (roomId: string, q = '') => {
      setLoadingMsgs(true);
      try {
        const qs = q.trim()
          ? `limit=100&q=${encodeURIComponent(q.trim())}`
          : 'limit=100';
        const res = await apiProxy<ApiResponse<ChatMessage[]>>(
          `chat/rooms/${roomId}/messages?${qs}`
        );
        setMessages(res.data ?? []);
        if (!q.trim()) {
          await markRoomRead(roomId);
        }
      } catch {
        setMessages([]);
      } finally {
        setLoadingMsgs(false);
        if (!q.trim()) {
          setTimeout(scrollToBottom, 60);
        }
      }
    },
    [markRoomRead, scrollToBottom]
  );

  useEffect(() => {
    if (!activeRoomId) {
      setMessages([]);
      return;
    }
    const timer = setTimeout(() => {
      void loadMessages(activeRoomId, searchQuery);
    }, searchQuery ? 250 : 0);
    return () => clearTimeout(timer);
  }, [activeRoomId, searchQuery, loadMessages]);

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
              title?: string;
              body?: string;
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
                        last_message_preview: (incoming.body || `[${incoming.message_type || 'text'}]`).slice(0, 120),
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
            } else if (payload.type === 'message_updated' && payload.message && payload.room_id) {
              const updatedMsg = payload.message;
              if (activeRoomRef.current === payload.room_id) {
                setMessages((prev) =>
                  prev.map((m) => (m.id === updatedMsg.id ? updatedMsg : m))
                );
              }
            } else if (payload.type === 'notification' && payload.title) {
              if (
                typeof document !== 'undefined' &&
                document.hidden &&
                typeof Notification !== 'undefined' &&
                Notification.permission === 'granted'
              ) {
                new Notification(payload.title, { body: payload.body || '' });
              } else if (payload.body) {
                toast(`${payload.title}: ${payload.body}`, 'info');
              }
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
  }, [user, markRoomRead, refreshChatsCount, reloadRooms, scrollToBottom, toast]);

  const sendRichMessage = async (payload: {
    body: string;
    message_type?: 'text' | 'image' | 'location' | 'viewing_card';
    metadata?: Record<string, unknown>;
  }) => {
    if (!activeRoomId || sending || isBlocked) return false;
    setSending(true);
    try {
      const mType = payload.message_type ?? 'text';
      if (mType === 'text' && wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
        wsRef.current.send(
          JSON.stringify({
            type: 'send_message',
            room_id: activeRoomId,
            body: payload.body,
            message_type: 'text',
          })
        );
        wsRef.current.send(
          JSON.stringify({ type: 'typing', room_id: activeRoomId, is_typing: false })
        );
        return true;
      }
      const res = await apiProxy<ApiResponse<ChatMessage>>(
        `chat/rooms/${activeRoomId}/messages`,
        {
          method: 'POST',
          body: JSON.stringify({
            body: payload.body,
            message_type: mType,
            metadata: payload.metadata,
          }),
        }
      );
      if (res?.data) {
        setMessages((prev) =>
          prev.some((m) => m.id === res.data.id) ? prev : [...prev, res.data]
        );
        setRooms((prev) =>
          prev.map((r) =>
            r.id === activeRoomId
              ? {
                  ...r,
                  last_message_preview: (res.data.body || `[${mType}]`).slice(0, 120),
                  last_message_at: res.data.created_at,
                }
              : r
          )
        );
        setTimeout(scrollToBottom, 50);
      }
      return true;
    } catch {
      toast(dict.chatStartError, 'error');
      return false;
    } finally {
      setSending(false);
    }
  };

  const handleDraftChange = (val: string) => {
    setDraft(val);
    if (!activeRoomId || isBlocked || !wsRef.current || wsRef.current.readyState !== WebSocket.OPEN) return;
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
    if (!text) return;
    setDraft('');
    const ok = await sendRichMessage({ body: text, message_type: 'text' });
    if (!ok) setDraft(text);
  };

  const handleImagePick = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file || !activeRoomId || isBlocked) return;
    setUploading(true);
    try {
      const fd = new FormData();
      fd.append('files', file);
      const res = await fetch('/api/proxy/uploads/images?category=chat', {
        method: 'POST',
        body: fd,
      });
      if (!res.ok) throw new Error('upload failed');
      const json = (await res.json()) as ApiResponse<{ urls: Array<{ original: string; thumbnail: string }> }>;
      const first = json?.data?.urls?.[0];
      if (!first?.original) throw new Error('no url returned');
      await sendRichMessage({
        body: file.name.slice(0, 120),
        message_type: 'image',
        metadata: {
          image_url: first.original,
          thumbnail_url: first.thumbnail || first.original,
        },
      });
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setUploading(false);
    }
  };

  const handleSendLocation = async (e: React.FormEvent) => {
    e.preventDefault();
    const lat = Number(locLat);
    const lng = Number(locLng);
    if (!Number.isFinite(lat) || !Number.isFinite(lng)) return;
    const ok = await sendRichMessage({
      body: locLabel.trim() || `${lat.toFixed(5)}, ${lng.toFixed(5)}`,
      message_type: 'location',
      metadata: { latitude: lat, longitude: lng, label: locLabel.trim() },
    });
    if (ok) {
      setLocationOpen(false);
      setLocLabel('');
    }
  };

  const handleSendViewingCard = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!viewDate || !viewTime.trim()) return;
    const ok = await sendRichMessage({
      body: viewNote.trim(),
      message_type: 'viewing_card',
      metadata: {
        viewing_date: viewDate,
        viewing_time: viewTime.trim(),
        note: viewNote.trim(),
      },
    });
    if (ok) {
      setViewingOpen(false);
      setViewNote('');
    }
  };

  const handleViewingDecision = async (msgId: string, status: 'confirmed' | 'declined') => {
    if (!activeRoomId) return;
    try {
      const res = await apiProxy<ApiResponse<ChatMessage>>(
        `chat/rooms/${activeRoomId}/messages/${msgId}/viewing`,
        {
          method: 'PATCH',
          body: JSON.stringify({ status }),
        }
      );
      if (res?.data) {
        setMessages((prev) => prev.map((m) => (m.id === msgId ? res.data : m)));
      }
      toast(status === 'confirmed' ? dict.apptConfirmed : dict.apptDeclined, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const handleToggleBlock = async () => {
    if (!activeRoom) return;
    const targetId = activeRoom.counterpart_id;
    try {
      if (activeRoom.is_blocked_by_me) {
        await apiProxy(`chat/blocks/${targetId}`, { method: 'DELETE' });
        setRooms((prev) =>
          prev.map((r) => (r.counterpart_id === targetId ? { ...r, is_blocked_by_me: false } : r))
        );
        toast(dict.chatUnblockUser, 'success');
      } else {
        await apiProxy('chat/blocks', {
          method: 'POST',
          body: JSON.stringify({ user_id: targetId, reason: 'user_action' }),
        });
        setRooms((prev) =>
          prev.map((r) => (r.counterpart_id === targetId ? { ...r, is_blocked_by_me: true } : r))
        );
        toast(dict.chatBlockUser, 'info');
      }
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const handleReportSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!activeRoomId) return;
    try {
      await apiProxy(`chat/rooms/${activeRoomId}/report`, {
        method: 'POST',
        body: JSON.stringify({
          reason: reportReason,
          details: reportDetails.trim(),
        }),
      });
      setReportOpen(false);
      setReportDetails('');
      toast(dict.chatReportSent, 'success');
    } catch {
      toast(dict.contactError, 'error');
    }
  };

  const handleTogglePush = async () => {
    setPushBusy(true);
    try {
      if (pushDeviceId) {
        await apiProxy(`notifications/devices/${pushDeviceId}`, { method: 'DELETE' });
        setPushDeviceId(null);
        toast(dict.chatPushDisabled, 'info');
      } else {
        if (typeof Notification !== 'undefined' && Notification.permission === 'default') {
          await Notification.requestPermission().catch(() => undefined);
        }
        const endpoint = `https://bf-property.local/webpush/${user?.id ?? 'anon'}-${Date.now()}`;
        const res = await apiProxy<ApiResponse<PushSubscriptionItem>>('notifications/devices', {
          method: 'POST',
          body: JSON.stringify({
            platform: 'web',
            endpoint_or_token: endpoint,
            enabled: true,
          }),
        });
        if (res?.data?.id) setPushDeviceId(res.data.id);
        toast(dict.chatPushEnabled, 'success');
      }
    } catch {
      toast(dict.contactError, 'error');
    } finally {
      setPushBusy(false);
    }
  };

  const openRoom = (id: string) => {
    setActiveRoomId(id);
    setSearchQuery('');
    setSearchOpen(false);
    setMobileShowPane(true);
  };

  const renderMessageContent = (m: ChatMessage, mine: boolean) => {
    const mType = m.message_type || 'text';
    const meta = m.metadata || {};

    if (mType === 'image' && meta.image_url) {
      const thumb = resolveImageUrl(meta.thumbnail_url || meta.image_url);
      const full = resolveImageUrl(meta.image_url);
      return (
        <div className={`${styles.imgBubble} ${mine ? styles.bubbleMine : styles.bubbleOther}`}>
          <img
            src={thumb}
            alt={m.body || 'Chat image'}
            className={styles.chatImage}
            onClick={() => setLightboxUrl(full)}
          />
          {m.body ? <div className={styles.imgCaption}>{m.body}</div> : null}
        </div>
      );
    }

    if (mType === 'location' && typeof meta.latitude === 'number' && typeof meta.longitude === 'number') {
      const mapsUrl = `https://www.google.com/maps?q=${encodeURIComponent(`${meta.latitude},${meta.longitude}`)}`;
      return (
        <div className={styles.richCard}>
          <div className={styles.richCardTitle}>
            <MapPin size={15} color="#0d9488" />
            <span>{meta.label || dict.chatLocationLabel}</span>
          </div>
          <div className={styles.richCardSub}>
            {meta.latitude.toFixed(5)}, {meta.longitude.toFixed(5)}
          </div>
          <a
            href={mapsUrl}
            target="_blank"
            rel="noopener noreferrer"
            className="btn btn-secondary btn-sm"
            style={{ alignSelf: 'flex-start' }}
          >
            <ExternalLink size={13} />
            <span>{dict.chatOpenMaps}</span>
          </a>
        </div>
      );
    }

    if (mType === 'viewing_card') {
      const st = meta.status || 'pending';
      const statusLabel =
        st === 'confirmed'
          ? dict.apptConfirmed
          : st === 'declined'
            ? dict.apptDeclined
            : dict.apptPending;
      const statusClass =
        st === 'confirmed'
          ? styles.statusConfirmed
          : st === 'declined'
            ? styles.statusDeclined
            : styles.statusPending;
      return (
        <div className={styles.richCard} data-testid="viewing-card-bubble">
          <div className={styles.richCardTitle}>
            <Calendar size={15} color="var(--primary)" />
            <span>{dict.chatViewingCardTitle}</span>
          </div>
          <div className={styles.richCardSub}>
            <strong>{meta.viewing_date}</strong> · {meta.viewing_time}
          </div>
          {meta.note ? <div style={{ fontSize: '0.84rem' }}>{meta.note}</div> : null}
          <span className={`${styles.statusTag} ${statusClass}`}>{statusLabel}</span>
          {!mine && st === 'pending' ? (
            <div className={styles.viewingActions}>
              <button
                type="button"
                className="btn btn-primary btn-sm"
                onClick={() => void handleViewingDecision(m.id, 'confirmed')}
              >
                {dict.confirmViewing}
              </button>
              <button
                type="button"
                className="btn btn-danger btn-sm"
                onClick={() => void handleViewingDecision(m.id, 'declined')}
              >
                {dict.declineViewing}
              </button>
            </div>
          ) : null}
        </div>
      );
    }

    return (
      <div className={`${styles.bubble} ${mine ? styles.bubbleMine : styles.bubbleOther}`}>
        {m.body}
      </div>
    );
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
              <div className={styles.headerActions}>
                <Link href={`/properties/${activeRoom.property_slug}`} className={styles.propCardLink}>
                  <span>{formatMoney(activeRoom.property_price)}</span>
                  <ExternalLink size={13} />
                </Link>
                {activeRoom.counterpart_role === 'buyer' ? (
                  <button
                    type="button"
                    className={styles.actionBtn}
                    title={dict.crmFromChat}
                    aria-label={dict.crmFromChat}
                    onClick={() => {
                      void apiProxy('crm/leads', {
                        method: 'POST',
                        body: JSON.stringify({
                          property_id: activeRoom.property_id,
                          contact_user_id: activeRoom.buyer_id,
                          chat_room_id: activeRoom.id,
                          contact_name: activeRoom.counterpart_name,
                          stage: 'contacted',
                          notes: 'Added from chat',
                        }),
                      })
                        .then(() => toast(dict.crmLeadAdded, 'success'))
                        .catch(() => toast(dict.contactError, 'error'));
                    }}
                  >
                    <UserPlus size={15} />
                  </button>
                ) : null}
                <button
                  type="button"
                  className={`${styles.actionBtn} ${searchOpen ? styles.actionBtnActive : ''}`}
                  title={dict.chatSearchPlaceholder}
                  aria-label={dict.chatSearchPlaceholder}
                  onClick={() => setSearchOpen((v) => !v)}
                >
                  <Search size={15} />
                </button>
                <button
                  type="button"
                  className={`${styles.actionBtn} ${pushDeviceId ? styles.actionBtnActive : ''}`}
                  title={dict.chatPushAlerts}
                  aria-label={dict.chatPushAlerts}
                  disabled={pushBusy}
                  onClick={() => void handleTogglePush()}
                >
                  {pushDeviceId ? <Bell size={15} /> : <BellOff size={15} />}
                </button>
                <button
                  type="button"
                  className={`${styles.actionBtn} ${activeRoom.is_blocked_by_me ? styles.actionBtnDanger : ''}`}
                  title={activeRoom.is_blocked_by_me ? dict.chatUnblockUser : dict.chatBlockUser}
                  aria-label={activeRoom.is_blocked_by_me ? dict.chatUnblockUser : dict.chatBlockUser}
                  onClick={() => void handleToggleBlock()}
                >
                  <Ban size={15} />
                </button>
                <button
                  type="button"
                  className={`${styles.actionBtn} ${styles.actionBtnDanger}`}
                  title={dict.chatReportUser}
                  aria-label={dict.chatReportUser}
                  onClick={() => setReportOpen(true)}
                >
                  <Flag size={15} />
                </button>
              </div>
            </div>

            {searchOpen ? (
              <div className={styles.searchBar}>
                <Search size={15} color="var(--text-muted)" />
                <input
                  type="search"
                  className="input"
                  style={{ padding: '0.35rem 0.6rem', fontSize: '0.86rem', flex: 1 }}
                  value={searchQuery}
                  onChange={(e) => setSearchQuery(e.target.value)}
                  placeholder={dict.chatSearchPlaceholder}
                  autoFocus
                />
                {searchQuery ? (
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm"
                    onClick={() => setSearchQuery('')}
                  >
                    <X size={14} />
                  </button>
                ) : null}
              </div>
            ) : null}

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
                      {renderMessageContent(m, mine)}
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

            {isBlocked ? (
              <div className={styles.blockedBanner}>
                <span>
                  {activeRoom.is_blocked_by_me ? dict.chatBlockedByMe : dict.chatBlockedByOther}
                </span>
                {activeRoom.is_blocked_by_me ? (
                  <button type="button" className="btn btn-secondary btn-sm" onClick={() => void handleToggleBlock()}>
                    {dict.chatUnblockUser}
                  </button>
                ) : null}
              </div>
            ) : (
              <form className={styles.composer} onSubmit={handleSend}>
                <input
                  ref={fileInputRef}
                  type="file"
                  accept="image/jpeg,image/png,image/webp"
                  style={{ display: 'none' }}
                  onChange={(e) => void handleImagePick(e)}
                />
                <button
                  type="button"
                  className={styles.attachBtn}
                  title={dict.chatAttachImage}
                  aria-label={dict.chatAttachImage}
                  disabled={uploading || sending}
                  onClick={() => fileInputRef.current?.click()}
                >
                  <ImageIcon size={16} />
                </button>
                <button
                  type="button"
                  className={styles.attachBtn}
                  title={dict.chatShareLocation}
                  aria-label={dict.chatShareLocation}
                  disabled={sending}
                  onClick={() => {
                    setLocLabel(activeRoom.property_name);
                    setLocationOpen(true);
                  }}
                >
                  <MapPin size={16} />
                </button>
                <button
                  type="button"
                  className={styles.attachBtn}
                  title={dict.chatSendViewingCard}
                  aria-label={dict.chatSendViewingCard}
                  disabled={sending}
                  onClick={() => setViewingOpen(true)}
                >
                  <Calendar size={16} />
                </button>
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
            )}
          </>
        )}
      </section>

      {locationOpen ? (
        <div className={styles.modalBackdrop} onClick={() => setLocationOpen(false)}>
          <form className={styles.modalBox} onClick={(e) => e.stopPropagation()} onSubmit={handleSendLocation}>
            <h3 style={{ margin: 0 }}>{dict.chatShareLocation}</h3>
            <label className="field">
              <span className="field-label">{dict.chatLocationLabel}</span>
              <input className="input" value={locLabel} onChange={(e) => setLocLabel(e.target.value)} maxLength={160} />
            </label>
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '0.5rem' }}>
              <label className="field">
                <span className="field-label">Latitude</span>
                <input className="input" type="number" step="any" required value={locLat} onChange={(e) => setLocLat(e.target.value)} />
              </label>
              <label className="field">
                <span className="field-label">Longitude</span>
                <input className="input" type="number" step="any" required value={locLng} onChange={(e) => setLocLng(e.target.value)} />
              </label>
            </div>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setLocationOpen(false)}>
                {dict.cancel}
              </button>
              <button type="submit" className="btn btn-primary btn-sm" disabled={sending}>
                {dict.chatSend}
              </button>
            </div>
          </form>
        </div>
      ) : null}

      {viewingOpen ? (
        <div className={styles.modalBackdrop} onClick={() => setViewingOpen(false)}>
          <form className={styles.modalBox} onClick={(e) => e.stopPropagation()} onSubmit={handleSendViewingCard}>
            <h3 style={{ margin: 0 }}>{dict.chatSendViewingCard}</h3>
            <label className="field">
              <span className="field-label">{dict.viewingDate}</span>
              <input className="input" type="date" required value={viewDate} onChange={(e) => setViewDate(e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.viewingTime}</span>
              <input className="input" required value={viewTime} onChange={(e) => setViewTime(e.target.value)} maxLength={40} />
            </label>
            <label className="field">
              <span className="field-label">{dict.reportDetails}</span>
              <textarea className="textarea" value={viewNote} onChange={(e) => setViewNote(e.target.value)} maxLength={300} />
            </label>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setViewingOpen(false)}>
                {dict.cancel}
              </button>
              <button type="submit" className="btn btn-primary btn-sm" disabled={sending}>
                {dict.chatSend}
              </button>
            </div>
          </form>
        </div>
      ) : null}

      {reportOpen ? (
        <div className={styles.modalBackdrop} onClick={() => setReportOpen(false)}>
          <form className={styles.modalBox} onClick={(e) => e.stopPropagation()} onSubmit={handleReportSubmit}>
            <h3 style={{ margin: 0 }}>{dict.chatReportUser}</h3>
            <label className="field">
              <span className="field-label">{dict.reportReason}</span>
              <select className="select" value={reportReason} onChange={(e) => setReportReason(e.target.value)}>
                <option value="spam">Spam</option>
                <option value="scam">Scam / Fraud</option>
                <option value="harassment">Harassment</option>
                <option value="inappropriate">Inappropriate Content</option>
              </select>
            </label>
            <label className="field">
              <span className="field-label">{dict.reportDetails}</span>
              <textarea className="textarea" value={reportDetails} onChange={(e) => setReportDetails(e.target.value)} maxLength={1000} />
            </label>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.5rem' }}>
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => setReportOpen(false)}>
                {dict.cancel}
              </button>
              <button type="submit" className="btn btn-danger btn-sm">
                {dict.reportSubmit}
              </button>
            </div>
          </form>
        </div>
      ) : null}

      {lightboxUrl ? (
        <div className={styles.modalBackdrop} onClick={() => setLightboxUrl(null)}>
          <img src={lightboxUrl} alt="Full view" className={styles.lightboxImg} />
        </div>
      ) : null}
    </div>
  );
}
