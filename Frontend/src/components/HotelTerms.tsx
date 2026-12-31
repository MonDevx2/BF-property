import type { Dictionary } from '@/lib/i18n';
import type { HotelInfo } from '@/lib/types';
import { fill } from '@/lib/hotel';
import styles from './Hotel.module.css';

export function HotelTerms({ terms, dict }: { terms: HotelInfo['terms']; dict: Dictionary }) {
  return (
    <section className={`card ${styles.terms}`}>
      <h2 className={styles.panelTitle}>{dict.hotelTermsTitle}</h2>
      <ul>
        <li>
          {terms.deposit_percent > 0
            ? fill(dict.hotelTermDeposit, { percent: terms.deposit_percent, hours: terms.hold_hours })
            : dict.hotelTermNoDeposit}
        </li>
        <li>
          {terms.late_cancel_fee_percent > 0
            ? fill(dict.hotelTermFreeCancel, { days: terms.free_cancel_days, percent: terms.late_cancel_fee_percent })
            : dict.hotelCancelFree}
        </li>
        <li>{fill(dict.hotelTermNoShow, { percent: terms.no_show_fee_percent })}</li>
      </ul>
    </section>
  );
}
