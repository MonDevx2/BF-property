'use client';

import React, { useState } from 'react';
import { BadgeCheck, Lock, MessageSquareQuote, Star } from 'lucide-react';
import type { AgentReview, AgentReviewsResponse, ApiResponse } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { resolveImageUrl } from '@/lib/property-helpers';
import { useApp } from './AppShell';

export function AgentReviewsSection({
  agentId,
  initialData,
}: {
  agentId: string;
  initialData: AgentReviewsResponse;
}) {
  const { user, dict, locale, toast } = useApp();
  const [data, setData] = useState<AgentReviewsResponse>(initialData);
  const [rating, setRating] = useState(5);
  const [comment, setComment] = useState('');
  const [submitting, setSubmitting] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!user) return;
    setSubmitting(true);
    try {
      await apiProxy<ApiResponse<AgentReview>>(`agents/${encodeURIComponent(agentId)}/reviews`, {
        method: 'POST',
        body: JSON.stringify({
          rating,
          comment: comment.trim(),
        }),
      });
      const refreshed = await apiProxy<ApiResponse<AgentReviewsResponse>>(
        `agents/${encodeURIComponent(agentId)}/reviews`
      );
      if (refreshed?.data) {
        setData(refreshed.data);
      }
      setComment('');
      toast(dict.agentReviewSuccess, 'success');
    } catch {
      toast(dict.agentReviewLocked, 'error');
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <section
      className="card"
      style={{ padding: '1.35rem', display: 'flex', flexDirection: 'column', gap: '1rem' }}
      data-testid="agent-reviews-section"
    >
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '0.75rem' }}>
        <h2 style={{ margin: 0, display: 'inline-flex', alignItems: 'center', gap: '0.5rem' }}>
          <MessageSquareQuote size={20} color="var(--primary)" /> {dict.agentReviewsTitle} ({data.review_count})
        </h2>
        <div style={{ display: 'inline-flex', alignItems: 'center', gap: '0.4rem', fontWeight: 700, fontSize: '1.1rem' }}>
          <Star size={18} fill="#f59e0b" color="#f59e0b" />
          <span>{data.review_count > 0 ? data.avg_rating.toFixed(1) : '—'} / 5.0</span>
        </div>
      </div>

      {data.can_review && user ? (
        <form
          onSubmit={handleSubmit}
          style={{
            padding: '1rem',
            borderRadius: 12,
            background: 'var(--surface-alt)',
            display: 'flex',
            flexDirection: 'column',
            gap: '0.65rem',
          }}
        >
          <strong style={{ fontSize: '0.92rem' }}>{dict.agentReviewWrite}</strong>
          <div style={{ display: 'flex', gap: '0.3rem', alignItems: 'center' }} role="group" aria-label="Rating">
            {[1, 2, 3, 4, 5].map((star) => (
              <button
                key={star}
                type="button"
                aria-label={`${star} stars`}
                onClick={() => setRating(star)}
                style={{ background: 'transparent', border: 'none', cursor: 'pointer', padding: 2 }}
              >
                <Star size={22} fill={star <= rating ? '#f59e0b' : 'none'} color="#f59e0b" />
              </button>
            ))}
          </div>
          <textarea
            className="textarea"
            rows={3}
            maxLength={1000}
            placeholder={dict.agentReviewCommentPlaceholder}
            value={comment}
            onChange={(e) => setComment(e.target.value)}
          />
          <div>
            <button type="submit" className="btn btn-primary btn-sm" disabled={submitting}>
              {submitting ? dict.loading : dict.agentReviewSubmit}
            </button>
          </div>
        </form>
      ) : (
        <div
          style={{
            padding: '0.7rem 0.9rem',
            borderRadius: 10,
            background: 'var(--surface-alt)',
            color: 'var(--text-muted)',
            fontSize: '0.84rem',
            display: 'inline-flex',
            alignItems: 'center',
            gap: '0.45rem',
          }}
        >
          <Lock size={14} /> {dict.agentReviewLocked}
        </div>
      )}

      {data.items.length === 0 ? (
        <div className="empty-state">{dict.agentReviewsEmpty}</div>
      ) : (
        <div style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
          {data.items.map((rev) => (
            <article
              key={rev.id}
              style={{
                padding: '0.9rem 1rem',
                borderRadius: 12,
                border: '1px solid var(--border)',
                display: 'flex',
                flexDirection: 'column',
                gap: '0.45rem',
              }}
            >
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '0.5rem', flexWrap: 'wrap' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '0.55rem' }}>
                  <img
                    src={resolveImageUrl(rev.reviewer_photo_url)}
                    alt={rev.reviewer_name}
                    style={{ width: 32, height: 32, borderRadius: '50%', objectFit: 'cover' }}
                  />
                  <div>
                    <strong style={{ fontSize: '0.9rem' }}>{rev.reviewer_name}</strong>
                    {rev.is_verified_interaction ? (
                      <span
                        style={{
                          marginLeft: 8,
                          fontSize: '0.74rem',
                          color: '#059669',
                          display: 'inline-flex',
                          alignItems: 'center',
                          gap: 3,
                          fontWeight: 600,
                        }}
                      >
                        <BadgeCheck size={12} /> {dict.agentReviewVerified}
                      </span>
                    ) : null}
                  </div>
                </div>
                <div style={{ display: 'inline-flex', alignItems: 'center', gap: 2 }}>
                  {[1, 2, 3, 4, 5].map((s) => (
                    <Star key={s} size={14} fill={s <= rev.rating ? '#f59e0b' : 'none'} color="#f59e0b" />
                  ))}
                  <span style={{ fontSize: '0.75rem', color: 'var(--text-muted)', marginLeft: 6 }}>
                    {new Date(rev.updated_at).toLocaleDateString(locale === 'th' ? 'th-TH' : locale === 'zh' ? 'zh-CN' : 'en-US')}
                  </span>
                </div>
              </div>
              {rev.comment ? <p style={{ margin: 0, fontSize: '0.9rem', lineHeight: 1.5 }}>{rev.comment}</p> : null}
            </article>
          ))}
        </div>
      )}
    </section>
  );
}
