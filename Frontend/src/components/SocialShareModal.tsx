'use client';

import React, { useEffect, useMemo, useState } from 'react';
import { Check, Copy, Download, FileText, Share2, X } from 'lucide-react';
import type { SocialShareChannel } from '@/lib/types';
import { buildSocialShareUrls, SOCIAL_CHANNEL_META } from '@/lib/social-share';
import { useApp } from './AppShell';
import styles from './SocialShareModal.module.css';

interface SocialShareModalProps {
  open: boolean;
  onClose: () => void;
  title: string;
  shareTitle: string;
  shareUrl: string;
  ogImageUrl: string;
  downloadFilename?: string;
  caption: string;
  hashtags?: string[];
  onChannelAction?: (channel: SocialShareChannel) => void;
}

export function SocialShareModal({
  open,
  onClose,
  title,
  shareTitle,
  shareUrl,
  ogImageUrl,
  downloadFilename = 'bf-property-share-card.png',
  caption,
  hashtags = [],
  onChannelAction,
}: SocialShareModalProps) {
  const { dict, toast } = useApp();
  const [editedCaption, setEditedCaption] = useState(caption);
  const [copiedLink, setCopiedLink] = useState(false);
  const [copiedCaption, setCopiedCaption] = useState(false);
  const [downloading, setDownloading] = useState(false);
  const [canNativeShare, setCanNativeShare] = useState(false);

  useEffect(() => {
    if (open) {
      setEditedCaption(caption);
      setCopiedLink(false);
      setCopiedCaption(false);
      setCanNativeShare(typeof navigator !== 'undefined' && typeof navigator.share === 'function');
    }
  }, [open, caption]);

  const targets = useMemo(
    () =>
      buildSocialShareUrls({
        url: shareUrl,
        title: shareTitle,
        caption: editedCaption,
        hashtags,
      }),
    [shareUrl, shareTitle, editedCaption, hashtags]
  );

  if (!open) return null;

  const openSocial = (channel: Exclude<SocialShareChannel, 'copy_link' | 'copy_caption' | 'download_card' | 'native'>) => {
    const href = targets?.[channel];
    if (!href) return;
    window.open(href, '_blank', 'noopener,noreferrer');
    onChannelAction?.(channel);
  };

  const handleCopyLink = async () => {
    await navigator.clipboard?.writeText(shareUrl).catch(() => undefined);
    setCopiedLink(true);
    toast(dict.copiedLink, 'success');
    onChannelAction?.('copy_link');
    setTimeout(() => setCopiedLink(false), 2000);
  };

  const handleCopyCaption = async () => {
    await navigator.clipboard?.writeText(editedCaption).catch(() => undefined);
    setCopiedCaption(true);
    toast(dict.captionCopied, 'success');
    onChannelAction?.('copy_caption');
    setTimeout(() => setCopiedCaption(false), 2000);
  };

  const handleDownload = async () => {
    setDownloading(true);
    try {
      const resp = await fetch(ogImageUrl);
      if (!resp.ok) throw new Error('download failed');
      const blob = await resp.blob();
      const objUrl = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = objUrl;
      a.download = downloadFilename;
      document.body.appendChild(a);
      a.click();
      a.remove();
      URL.revokeObjectURL(objUrl);
      toast(dict.downloadCardSuccess, 'success');
      onChannelAction?.('download_card');
    } catch {
      window.open(ogImageUrl, '_blank', 'noopener,noreferrer');
    } finally {
      setDownloading(false);
    }
  };

  const handleNativeShare = async () => {
    if (!navigator.share) return;
    await navigator
      .share({ title: shareTitle, text: editedCaption, url: shareUrl })
      .then(() => onChannelAction?.('native'))
      .catch(() => undefined);
  };

  return (
    <div className={styles.backdrop} role="dialog" aria-modal="true" aria-label={title} onClick={onClose}>
      <div className={styles.card} onClick={(e) => e.stopPropagation()}>
        <div className={styles.header}>
          <h3>
            <Share2 size={18} color="var(--primary)" /> {title}
          </h3>
          <button type="button" className="btn btn-ghost btn-sm" onClick={onClose} aria-label={dict.cancel}>
            <X size={16} />
          </button>
        </div>

        <img src={ogImageUrl} alt={shareTitle} className={styles.preview} />

        <div className={styles.channelGrid}>
          {SOCIAL_CHANNEL_META.map((ch) => (
            <button
              key={ch.key}
              type="button"
              className={styles.channelBtn}
              style={{ backgroundColor: ch.color }}
              onClick={() => openSocial(ch.key)}
              disabled={!targets}
              aria-label={`Share on ${ch.label}`}
            >
              <span className={styles.channelBadge}>{ch.short}</span>
              <span>{ch.label}</span>
            </button>
          ))}
        </div>

        <div className="field">
          <span className="field-label">{dict.copyShareLink}</span>
          <div className={styles.linkRow}>
            <input className="input" readOnly value={shareUrl} onFocus={(e) => e.currentTarget.select()} />
            <button type="button" className="btn btn-secondary btn-sm" onClick={() => void handleCopyLink()}>
              {copiedLink ? <Check size={14} /> : <Copy size={14} />}
              <span>{dict.copyShareLink}</span>
            </button>
          </div>
        </div>

        <label className="field">
          <span className="field-label">{dict.shareCaptionLabel}</span>
          <textarea
            className={`input ${styles.captionBox}`}
            value={editedCaption}
            onChange={(e) => setEditedCaption(e.target.value)}
          />
        </label>

        <div className={styles.actions}>
          <div className={styles.actionsLeft}>
            <button type="button" className="btn btn-primary btn-sm" onClick={() => void handleCopyCaption()}>
              {copiedCaption ? <Check size={14} /> : <FileText size={14} />}
              <span>{dict.copyCaptionBtn}</span>
            </button>
            <button
              type="button"
              className="btn btn-secondary btn-sm"
              disabled={downloading}
              onClick={() => void handleDownload()}
            >
              <Download size={14} />
              <span>{dict.downloadCardBtn}</span>
            </button>
            {canNativeShare ? (
              <button type="button" className="btn btn-secondary btn-sm" onClick={() => void handleNativeShare()}>
                <Share2 size={14} />
                <span>{dict.nativeShareBtn}</span>
              </button>
            ) : null}
          </div>
          <button type="button" className="btn btn-ghost btn-sm" onClick={onClose}>
            {dict.cancel}
          </button>
        </div>
      </div>
    </div>
  );
}
