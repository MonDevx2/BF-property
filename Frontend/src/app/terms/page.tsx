import Link from 'next/link';
import { getPreferences } from '@/lib/api-server';
import { getDictionary } from '@/lib/i18n';

export const dynamic = 'force-dynamic';

export default async function TermsPage() {
  const { locale } = await getPreferences();
  const dict = getDictionary(locale);

  const sections =
    locale === 'en'
      ? [
          {
            title: '1. Platform Usage',
            body: 'Welcome to BF-property. By registering an account or browsing listings, you agree to follow these terms and provide accurate information.',
          },
          {
            title: '2. Account & Security',
            body: 'User accounts are registered and stored directly in BF-property’s PostgreSQL database with Argon2id password hashing and secure HTTP-only session cookies. You are responsible for keeping your password confidential.',
          },
          {
            title: '3. Property Listings & Media',
            body: 'When publishing a listing, you confirm you own or have permission to share all property details and uploaded images without infringing third-party rights.',
          },
          {
            title: '4. Inquiries',
            body: 'Information submitted through the Contact Owner form is shared solely with the listing owner so they can respond to your inquiry.',
          },
          {
            title: '5. Updates to Terms',
            body: 'We may update these terms periodically to reflect new features or legal requirements.',
          },
        ]
      : locale === 'zh'
      ? [
          {
            title: '1. 平台使用规则',
            body: '欢迎使用 BF-property。注册账号或浏览房源即表示您同意遵守本条款并提供真实准确的信息。',
          },
          {
            title: '2. 账号与安全',
            body: '用户账号直接注册并存储在 BF-property 的 PostgreSQL 数据库中，密码采用 Argon2id 加密，并使用安全的 HTTP-only 会话 Cookie。请妥善保管您的密码。',
          },
          {
            title: '3. 房源与图片内容',
            body: '发布房源时，您需确保拥有相应房源信息与上传图片的使用权限，不得侵犯第三方合法权益。',
          },
          {
            title: '4. 咨询',
            body: '通过“联系业主”表单提交的联系信息仅发送给对应房源业主用于回复您的咨询。',
          },
          {
            title: '5. 条款更新',
            body: '我们可能会根据平台功能或法规要求定期更新本条款。',
          },
        ]
      : [
          {
            title: '1. การใช้งานแพลตฟอร์ม',
            body: 'ยินดีต้อนรับสู่ BF-property การสมัครสมาชิกหรือเข้าใช้งานเว็บไซต์ถือว่าท่านยอมรับข้อตกลงและยินดีให้ข้อมูลที่ถูกต้องเป็นจริง',
          },
          {
            title: '2. บัญชีผู้ใช้และความปลอดภัย',
            body: 'บัญชีผู้ใช้งานจะถูกสมัครและจัดเก็บในฐานข้อมูล PostgreSQL ของระบบ BF-property โดยตรง ด้วยการเข้ารหัสรหัสผ่านแบบ Argon2id และคุกกี้แบบ HTTP-only ผู้ใช้งานมีหน้าที่เก็บรักษารหัสผ่านของตนเป็นความลับ',
          },
          {
            title: '3. การลงประกาศและรูปภาพ',
            body: 'ผู้ลงประกาศยืนยันว่าเป็นเจ้าของหรือมีสิทธิ์โดยชอบธรรมในการเผยแพร่ข้อมูลและรูปภาพที่อัปโหลด โดยไม่ละเมิดสิทธิ์ของบุคคลอื่น',
          },
          {
            title: '4. การติดต่อสอบถาม',
            body: 'ข้อมูลที่ส่งผ่านแบบฟอร์มติดต่อเจ้าของประกาศจะถูกส่งไปยังเจ้าของประกาศนั้นเท่านั้นเพื่อให้สามารถติดต่อกลับได้',
          },
          {
            title: '5. การเปลี่ยนแปลงเงื่อนไข',
            body: 'ทีมงานขอสงวนสิทธิ์ในการปรับปรุงเงื่อนไขการใช้งานให้สอดคล้องกับฟีเจอร์และกฎหมายที่เกี่ยวข้อง',
          },
        ];

  return (
    <div className="container" style={{ maxWidth: 820, paddingBottom: '3rem' }}>
      <div className="page-header">
        <h1 className="page-title">{dict.termsTitle}</h1>
        <p className="page-subtitle">{dict.termsUpdated}</p>
      </div>
      <div className="card" style={{ padding: '2rem', display: 'flex', flexDirection: 'column', gap: '1.25rem' }}>
        {sections.map((s) => (
          <section key={s.title}>
            <h2 style={{ margin: '0 0 0.4rem', fontSize: '1.1rem' }}>{s.title}</h2>
            <p style={{ margin: 0, color: 'var(--text-muted)', lineHeight: 1.7 }}>{s.body}</p>
          </section>
        ))}
        <Link href="/privacy">{dict.privacyTitle}</Link>
      </div>
    </div>
  );
}
