'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { FileText, Trash2 } from 'lucide-react';
import type { ApiResponse, Rental, RentalDetail, RentalFile, RentalRepair } from '@/lib/types';
import { apiProxy } from '@/lib/api-client';
import { fill, formatBaht, formatDay, formatMoment } from '@/lib/hotel';
import { billStatus, formatMonth, formatRate, repairStatus, todayInThailand } from '@/lib/rentals';
import { useApp } from './AppShell';
import { ConfirmButton } from './ConfirmButton';
import { RentalBillForm } from './RentalBillForm';
import hotel from './Hotel.module.css';
import styles from './Rental.module.css';

const PICTURES = 'image/jpeg,image/png,image/webp';

export function RentalClient({ initial }: { initial: RentalDetail }) {
  const { dict, locale } = useApp();
  const [detail, setDetail] = useState(initial);
  const { rental } = detail;

  const reload = async () => {
    const res = await apiProxy<ApiResponse<RentalDetail>>(`rentals/${rental.id}`);
    setDetail(res.data);
  };

  return (
    <div className="container" style={{ paddingBottom: '2.5rem' }}>
      <div className="page-header">
        <h1 className="page-title">{rental.room}</h1>
        <div className={hotel.facts}>
          {rental.ended_on ? <span className="badge badge-private">{dict.rentalEnded}</span> : null}
          <span>{fill(dict.rentalPerMonth, { rent: formatBaht(rental.rent, locale) })}</span>
          <span>{rental.is_owner ? rental.tenant_name : rental.owner_name}</span>
          {rental.property_slug ? <Link href={`/properties/${rental.property_slug}`}>{dict.exploreListings}</Link> : null}
        </div>
      </div>
      <div className={hotel.columns}>
        <div className={hotel.stack}>
          <Bills detail={detail} onDone={reload} />
          <Repairs detail={detail} onDone={reload} />
        </div>
        <div className={hotel.stack}>
          {rental.is_owner && !rental.tenant_joined && !rental.ended_on ? <Invite rental={rental} onDone={reload} /> : null}
          <Contract detail={detail} onDone={reload} />
          <Files detail={detail} onDone={reload} />
        </div>
      </div>
    </div>
  );
}

type Done = () => Promise<void>;

/** Runs one change, then reads the rental again */
function useChange(onDone: Done) {
  const { dict } = useApp();
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const run = async (path: string, init: RequestInit, problem = dict.rentalErrGeneric): Promise<boolean> => {
    setBusy(true);
    setError('');
    try {
      await apiProxy(path, init);
      await onDone();
      return true;
    } catch {
      setError(problem);
      return false;
    } finally {
      setBusy(false);
    }
  };
  const box = error ? (
    <div className="alert alert-error" role="alert">
      {error}
    </div>
  ) : null;
  return { run, busy, box };
}

function Bills({ detail: { rental, bills }, onDone }: { detail: RentalDetail; onDone: Done }) {
  const { dict, locale } = useApp();
  const [writing, setWriting] = useState(false);
  const last = (pick: 'water_to' | 'power_to', start: number) => bills.find((b) => b.status !== 'cancelled' && b[pick] !== null)?.[pick] ?? start;
  return (
    <section className={`card ${hotel.panel}`}>
      <div className={hotel.actions} style={{ justifyContent: 'space-between' }}>
        <h2 className={hotel.panelTitle}>{dict.rentalBills}</h2>
        {rental.is_owner && !writing ? (
          <button type="button" className="btn btn-secondary btn-sm" onClick={() => setWriting(true)}>
            {dict.rentalBillAdd}
          </button>
        ) : null}
      </div>
      {writing ? (
        <RentalBillForm
          rental={rental}
          meters={{ water: last('water_to', rental.water_start), power: last('power_to', rental.power_start) }}
          onSaved={() => {
            setWriting(false);
            void onDone();
          }}
          onClose={() => setWriting(false)}
        />
      ) : null}
      {bills.length === 0 ? <span className={hotel.small}>{dict.rentalNoBills}</span> : null}
      <div>
        {bills.map((bill) => {
          const status = billStatus(bill, dict);
          return (
            <Link key={bill.id} href={`/rentals/bills/${bill.id}`} className={`${styles.entry} ${styles.entryLink}`}>
              <div>
                <strong>{formatMonth(bill.month, locale)}</strong>
                <div className={hotel.small}>
                  {bill.paid_at
                    ? fill(dict.rentalPaidOn, { time: formatMoment(bill.paid_at, locale) })
                    : fill(dict.rentalDue, { day: formatDay(bill.due_on, locale) })}
                </div>
              </div>
              <div style={{ textAlign: 'right' }}>
                {bill.status === 'draft' ? null : <div>{formatBaht(bill.total, locale)}</div>}
                <span className={`badge ${status.badge}`}>{status.label}</span>
              </div>
            </Link>
          );
        })}
      </div>
    </section>
  );
}

function Repairs({ detail: { rental, repairs }, onDone }: { detail: RentalDetail; onDone: Done }) {
  const { dict } = useApp();
  const { run, busy, box } = useChange(onDone);
  const [writing, setWriting] = useState(false);

  const send = async (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const form = new FormData(e.currentTarget);
    const body = new FormData();
    body.set('title', String(form.get('title') ?? ''));
    body.set('detail', String(form.get('detail') ?? ''));
    for (const photo of form.getAll('photo').slice(0, 3)) {
      if (photo instanceof File && photo.size > 0) body.append('photo', photo);
    }
    if (await run(`rentals/${rental.id}/repairs`, { method: 'POST', body })) setWriting(false);
  };

  return (
    <section className={`card ${hotel.panel}`}>
      <div className={hotel.actions} style={{ justifyContent: 'space-between' }}>
        <h2 className={hotel.panelTitle}>{dict.rentalRepairs}</h2>
        {!rental.ended_on && !writing ? (
          <button type="button" className="btn btn-secondary btn-sm" onClick={() => setWriting(true)}>
            {dict.rentalRepairAdd}
          </button>
        ) : null}
      </div>
      {writing ? (
        <form className={hotel.stack} style={{ gap: '0.85rem' }} onSubmit={send}>
          <label className="field">
            <span className="field-label">{dict.rentalRepairTitle}</span>
            <input className="input" name="title" required maxLength={120} />
          </label>
          <label className="field">
            <span className="field-label">{dict.rentalRepairDetail}</span>
            <textarea className="textarea" name="detail" maxLength={2000} />
          </label>
          <label className="field">
            <span className="field-label">{dict.rentalRepairPhotos}</span>
            <input className="input" name="photo" type="file" multiple accept={PICTURES} />
          </label>
          {box}
          <div className={hotel.actions}>
            <button type="submit" className="btn btn-primary btn-sm" disabled={busy}>
              {busy ? dict.loading : dict.rentalRepairSend}
            </button>
            <button type="button" className="btn btn-secondary btn-sm" onClick={() => setWriting(false)}>
              {dict.cancel}
            </button>
          </div>
        </form>
      ) : null}
      {repairs.length === 0 && !writing ? <span className={hotel.small}>{dict.rentalNoRepairs}</span> : null}
      <div>
        {repairs.map((repair) => (
          <Repair key={repair.id} repair={repair} rental={rental} onDone={onDone} />
        ))}
      </div>
    </section>
  );
}

function Repair({ repair, rental, onDone }: { repair: RentalRepair; rental: Rental; onDone: Done }) {
  const { dict, locale } = useApp();
  const { run, busy, box } = useChange(onDone);
  const [visit, setVisit] = useState(repair.visit_on ?? '');
  const [answer, setAnswer] = useState(repair.answer);
  const status = repairStatus(repair, dict);
  const open = repair.status === 'new' || repair.status === 'planned';
  const save = (to: 'planned' | 'done' | 'cancelled') =>
    void run(`rental-repairs/${repair.id}`, {
      method: 'PATCH',
      body: JSON.stringify({ status: to, visit_on: visit || null, answer }),
    });
  return (
    <article className={styles.repair}>
      <div className={hotel.actions} style={{ justifyContent: 'space-between' }}>
        <strong>{repair.title}</strong>
        <span className={`badge ${status.badge}`}>{status.label}</span>
      </div>
      <span className={hotel.small}>{formatMoment(repair.created_at, locale)}</span>
      {repair.detail ? <p>{repair.detail}</p> : null}
      {repair.photos.length > 0 ? (
        <div className={styles.photos}>
          {repair.photos.map((id) => {
            const src = `/api/proxy/rental-repairs/${repair.id}/photos/${id}`;
            return (
              <a key={id} href={src} target="_blank" rel="noreferrer">
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img src={src} alt={dict.rentalRepairPhoto} loading="lazy" />
              </a>
            );
          })}
        </div>
      ) : null}
      {rental.is_owner && open ? (
        <div className={hotel.stack} style={{ gap: '0.7rem' }}>
          <div className={styles.fields}>
            <label className="field">
              <span className="field-label">{dict.rentalRepairVisit}</span>
              <input className="input" type="date" value={visit} onChange={(e) => setVisit(e.target.value)} />
            </label>
            <label className="field">
              <span className="field-label">{dict.rentalRepairAnswer}</span>
              <input className="input" maxLength={1000} value={answer} onChange={(e) => setAnswer(e.target.value)} />
            </label>
          </div>
          <div className={hotel.actions}>
            <button type="button" className="btn btn-primary btn-sm" disabled={busy || !visit} onClick={() => save('planned')}>
              {dict.rentalRepairPlan}
            </button>
            <button type="button" className="btn btn-secondary btn-sm" disabled={busy} onClick={() => save('done')}>
              {dict.rentalRepairDone}
            </button>
            <button type="button" className="btn btn-ghost btn-sm" disabled={busy} onClick={() => save('cancelled')}>
              {dict.rentalRepairCancel}
            </button>
          </div>
        </div>
      ) : (
        <>
          {repair.visit_on ? (
            <p>
              {dict.rentalRepairVisit} {formatDay(repair.visit_on, locale)}
            </p>
          ) : null}
          {repair.answer ? <p>{repair.answer}</p> : null}
          {open ? (
            <button type="button" className="btn btn-ghost btn-sm" style={{ justifySelf: 'start' }} disabled={busy} onClick={() => save('cancelled')}>
              {dict.rentalRepairCancel}
            </button>
          ) : null}
        </>
      )}
      {box}
    </article>
  );
}

function Invite({ rental, onDone }: { rental: Rental; onDone: Done }) {
  const { dict, locale, toast } = useApp();
  const [link, setLink] = useState('');
  const [until, setUntil] = useState(rental.invite_until);
  const [busy, setBusy] = useState(false);

  const make = async () => {
    setBusy(true);
    try {
      const res = await apiProxy<ApiResponse<{ code: string; until: string }>>(`rentals/${rental.id}/invite`, { method: 'POST' });
      // Behind the #, so the code never reaches a server log
      setLink(`${window.location.origin}/rentals/join#code=${res.data.code}`);
      setUntil(res.data.until);
    } catch {
      toast(dict.rentalErrChanged, 'error');
      await onDone().catch(() => undefined);
    } finally {
      setBusy(false);
    }
  };

  const share = async () => {
    const text = fill(dict.rentalShareText, { owner: rental.owner_name, room: rental.room });
    if (navigator.share) {
      await navigator.share({ text, url: link }).catch(() => undefined);
      return;
    }
    await navigator.clipboard?.writeText(`${text}\n${link}`).catch(() => undefined);
    toast(dict.copiedLink, 'success');
  };

  const day = until ? formatMoment(until, locale) : '';
  return (
    <section className={`card ${hotel.panel}`}>
      <h2 className={hotel.panelTitle}>{dict.rentalInviteTitle}</h2>
      <span className={hotel.small}>{dict.rentalInviteHow}</span>
      {link ? (
        <>
          <div className={styles.link} data-testid="invite-link">
            {link}
          </div>
          <span className={hotel.small}>{fill(dict.rentalInviteUntil, { day })}</span>
          <button type="button" className="btn btn-primary" onClick={() => void share()}>
            {dict.rentalShare}
          </button>
        </>
      ) : (
        <>
          {until ? <span className={hotel.small}>{fill(dict.rentalInviteWaiting, { day })}</span> : null}
          <button type="button" className="btn btn-primary" disabled={busy} onClick={() => void make()}>
            {until ? dict.rentalInviteAgain : dict.rentalInviteMake}
          </button>
        </>
      )}
    </section>
  );
}

function Contract({ detail: { rental }, onDone }: { detail: RentalDetail; onDone: Done }) {
  const { dict, locale } = useApp();
  const router = useRouter();
  const { run, busy, box } = useChange(onDone);
  const { run: runLast, busy: leaving, box: lastBox } = useChange(async () => router.push('/rentals'));
  const [ending, setEnding] = useState(false);
  const line = (label: string, value: React.ReactNode) => (
    <div>
      <dt>{label}</dt>
      <dd>{value}</dd>
    </div>
  );
  return (
    <section className={`card ${hotel.panel}`}>
      <h2 className={hotel.panelTitle}>{dict.rentalContract}</h2>
      <dl className={hotel.lines}>
        {line(
          dict.rentalPeriod,
          `${formatDay(rental.starts_on, locale)} – ${rental.ends_on ? formatDay(rental.ends_on, locale) : dict.rentalNoEnd}`
        )}
        {line(rental.is_owner ? dict.rentalTenant : dict.rentalOwner, rental.is_owner ? rental.tenant_name : rental.owner_name)}
        {rental.is_owner && rental.tenant_phone
          ? line(dict.rentalTenantPhone.split(' (')[0], <a href={`tel:${rental.tenant_phone.replace(/[^\d+]/g, '')}`}>{rental.tenant_phone}</a>)
          : null}
        {rental.deposit > 0 ? line(dict.rentalDeposit.split(' (')[0], formatBaht(rental.deposit, locale)) : null}
        {rental.water_rate ? line(dict.rentalLineWater, fill(dict.rentalPerUnit, { rate: formatRate(rental.water_rate, locale) })) : null}
        {rental.power_rate ? line(dict.rentalLinePower, fill(dict.rentalPerUnit, { rate: formatRate(rental.power_rate, locale) })) : null}
        {rental.ended_on ? (
          <>
            {line(dict.rentalEndDay, formatDay(rental.ended_on, locale))}
            {rental.deposit_returned !== null ? line(dict.rentalDepositBack, formatBaht(rental.deposit_returned, locale)) : null}
          </>
        ) : (
          <>
            {line(dict.rentalSchedule, fill(dict.rentalBillEvery, { day: rental.bill_day, n: rental.days_to_pay }))}
            {line(dict.rentalNextBill, formatDay(rental.next_bill_on, locale))}
          </>
        )}
      </dl>
      {rental.end_note ? <span className={hotel.small}>{rental.end_note}</span> : null}
      {box}
      {lastBox}
      {ending ? <End rental={rental} onDone={onDone} onClose={() => setEnding(false)} /> : null}
      {rental.is_owner && !rental.ended_on && !ending ? (
        <div className={hotel.actions}>
          <Link href={`/rentals/${rental.id}/edit`} className="btn btn-secondary btn-sm">
            {dict.rentalFormEdit}
          </Link>
          <button type="button" className="btn btn-secondary btn-sm" onClick={() => setEnding(true)}>
            {dict.rentalEnd}
          </button>
          {rental.tenant_joined ? (
            <ConfirmButton
              label={dict.rentalUnlink}
              question={dict.rentalUnlinkAsk}
              className="btn btn-ghost btn-sm"
              danger
              disabled={busy}
              onConfirm={() => void run(`rentals/${rental.id}/tenant`, { method: 'DELETE' })}
            />
          ) : (
            <ConfirmButton
              label={dict.rentalDelete}
              question={dict.rentalDeleteAsk}
              className="btn btn-ghost btn-sm"
              danger
              disabled={leaving}
              onConfirm={() => void runLast(`rentals/${rental.id}`, { method: 'DELETE' }, dict.rentalErrChanged)}
            />
          )}
        </div>
      ) : null}
    </section>
  );
}

function End({ rental, onDone, onClose }: { rental: Rental; onDone: Done; onClose: () => void }) {
  const { dict } = useApp();
  const { run, busy, box } = useChange(onDone);
  const [day, setDay] = useState(todayInThailand());
  const [back, setBack] = useState(String(rental.deposit));
  const [note, setNote] = useState('');
  const [relist, setRelist] = useState(true);
  const end = async (e: React.FormEvent) => {
    e.preventDefault();
    const body = JSON.stringify({ ended_on: day, deposit_returned: rental.deposit > 0 ? Number(back || 0) : null, note: note || null });
    const done = await run(`rentals/${rental.id}/end`, { method: 'POST', body });
    if (!done) return;
    if (rental.property_id && relist) {
      await apiProxy(`properties/${rental.property_id}/status`, { method: 'PATCH', body: JSON.stringify({ status: 1 }) }).catch(() => undefined);
    }
    onClose();
  };
  return (
    <form className={hotel.stack} style={{ gap: '0.8rem' }} onSubmit={end}>
      <span className={hotel.small}>{dict.rentalEndHow}</span>
      <label className="field">
        <span className="field-label">{dict.rentalEndDay}</span>
        <input className="input" type="date" required min={rental.starts_on} value={day} onChange={(e) => setDay(e.target.value)} />
      </label>
      {rental.deposit > 0 ? (
        <label className="field">
          <span className="field-label">{dict.rentalEndDeposit}</span>
          <input className="input" type="number" inputMode="numeric" required min={0} max={rental.deposit} value={back} onChange={(e) => setBack(e.target.value)} />
        </label>
      ) : null}
      <label className="field">
        <span className="field-label">{dict.rentalEndNote}</span>
        <input className="input" maxLength={500} value={note} onChange={(e) => setNote(e.target.value)} />
      </label>
      {rental.property_id ? (
        <label className={styles.check}>
          <input type="checkbox" checked={relist} onChange={(e) => setRelist(e.target.checked)} />
          <span>{dict.rentalRelist}</span>
        </label>
      ) : null}
      {box}
      <div className={hotel.actions}>
        <button type="submit" className="btn btn-danger btn-sm" disabled={busy}>
          {dict.rentalEnd}
        </button>
        <button type="button" className="btn btn-secondary btn-sm" onClick={onClose}>
          {dict.cancel}
        </button>
      </div>
    </form>
  );
}

function Files({ detail: { rental, files }, onDone }: { detail: RentalDetail; onDone: Done }) {
  const { dict } = useApp();
  const { run, busy, box } = useChange(onDone);
  if (!rental.is_owner && files.length === 0) return null;
  const add = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file) return;
    const body = new FormData();
    body.set('file', file);
    await run(`rentals/${rental.id}/files`, { method: 'POST', body }, dict.rentalFileBad);
  };
  const size = (file: RentalFile) => `${Math.max(1, Math.round(file.size / 1024)).toLocaleString()} KB`;
  return (
    <section className={`card ${hotel.panel}`}>
      <h2 className={hotel.panelTitle}>{dict.rentalFiles}</h2>
      {rental.is_owner ? <span className={hotel.small}>{dict.rentalFilesHint}</span> : null}
      {files.length === 0 ? <span className={hotel.small}>{dict.rentalFilesNone}</span> : null}
      <div>
        {files.map((file) => (
          <div key={file.id} className={styles.entry}>
            <a href={`/api/proxy/rentals/${rental.id}/files/${file.id}`} target="_blank" rel="noreferrer" className={hotel.facts} style={{ margin: 0 }}>
              <span>
                <FileText size={15} /> {file.name}
              </span>
              <span>{size(file)}</span>
            </a>
            {rental.is_owner ? (
              <button
                type="button"
                className="btn btn-ghost btn-sm"
                aria-label={fill(dict.rentalFileDelete, { name: file.name })}
                disabled={busy}
                onClick={() => void run(`rentals/${rental.id}/files/${file.id}`, { method: 'DELETE' })}
              >
                <Trash2 size={14} />
              </button>
            ) : null}
          </div>
        ))}
      </div>
      {box}
      {rental.is_owner && files.length < 10 ? (
        <label className="btn btn-secondary btn-sm" style={{ alignSelf: 'flex-start' }}>
          {busy ? dict.loading : dict.rentalFileAdd}
          <input type="file" className={styles.unseen} accept={`${PICTURES},application/pdf`} disabled={busy} onChange={(e) => void add(e)} />
        </label>
      ) : null}
    </section>
  );
}
