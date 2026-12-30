'use client';

import React, { useEffect, useState } from 'react';
import { Award, Share2 } from 'lucide-react';
import type { AgentSummary } from '@/lib/types';
import { buildAgentShareCaption } from '@/lib/social-share';
import { useApp } from './AppShell';
import { SocialShareModal } from './SocialShareModal';

export function AgentShareButton({ agent }: { agent: AgentSummary }) {
  const { dict, locale } = useApp();
  const [open, setOpen] = useState(false);
  const [shareUrl, setShareUrl] = useState(`/agents/${encodeURIComponent(agent.id)}`);

  useEffect(() => {
    if (typeof window !== 'undefined') {
      setShareUrl(`${window.location.origin}/agents/${encodeURIComponent(agent.id)}`);
    }
  }, [agent.id]);

  const { caption, hashtags } = buildAgentShareCaption(agent, { url: shareUrl, locale });
  const ogImageUrl = `/agents/${encodeURIComponent(agent.id)}/opengraph-image`;

  return (
    <>
      <button type="button" className="btn btn-secondary btn-sm" onClick={() => setOpen(true)}>
        {agent.is_verified_agent ? <Award size={15} /> : <Share2 size={15} />}
        <span>{dict.shareAgentCertBtn}</span>
      </button>
      <SocialShareModal
        open={open}
        onClose={() => setOpen(false)}
        title={dict.shareAgentCertTitle}
        shareTitle={`${agent.display_name} | BF-property`}
        shareUrl={shareUrl}
        ogImageUrl={ogImageUrl}
        downloadFilename={`bf-property-agent-${agent.id.slice(0, 8)}.png`}
        caption={caption}
        hashtags={hashtags}
      />
    </>
  );
}
