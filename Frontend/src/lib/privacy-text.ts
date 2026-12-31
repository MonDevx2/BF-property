import type { Locale } from './types';

export interface TextSection {
  title: string;
  body?: string;
  items?: string[];
}

/** The privacy policy. Each line describes what the code does today: change both together. */
export const PRIVACY: Record<Locale, { updated: string; sections: TextSection[] }> = {
  th: {
    updated: 'ปรับปรุงล่าสุด 31 ธันวาคม 2569 ใช้กับเว็บและแอป BF-property',
    sections: [
      {
        title: '1. ข้อมูลที่เราเก็บ',
        items: [
          'บัญชี: อีเมล ชื่อ และรหัสผ่านที่เข้ารหัสแบบย้อนกลับไม่ได้ ส่วนเบอร์โทร เพศ วันเกิด รูป และข้อความแนะนำตัว จะเก็บเมื่อคุณกรอกเอง',
          'ประกาศ: รายละเอียด ที่อยู่ ตำแหน่งบนแผนที่ รูป และอีเมลติดต่อที่คุณใส่',
          'การติดต่อ: ข้อความ รูป และตำแหน่งที่ส่งในแชท ข้อความสอบถาม และนัดชม',
          'การชำระเงิน: สลิปที่คุณส่งเมื่อซื้อการดันประกาศ',
          'การใช้งาน: รายการโปรด การค้นหาที่บันทึกไว้ เวลาเข้าสู่ระบบล่าสุด และบันทึกความปลอดภัย เช่น การเข้าสู่ระบบที่ไม่สำเร็จ',
          'เครื่องของคุณ: ที่อยู่สำหรับส่งการแจ้งเตือน เมื่อคุณเปิดแจ้งเตือนบนเครื่องนั้น',
          'คุกกี้: ใช้จำการเข้าสู่ระบบ ภาษา สกุลเงิน และธีม',
        ],
      },
      {
        title: '2. เราใช้ข้อมูลทำอะไร',
        body: 'เพื่อแสดงประกาศ ให้ผู้ซื้อกับผู้ขายติดต่อกันได้ แจ้งเตือนเรื่องที่เกี่ยวกับคุณ จองห้องพัก ตรวจประกาศและเรื่องร้องเรียน และป้องกันการใช้งานผิดปกติ จดหมายข่าวส่งให้เฉพาะคนที่กดยืนยันรับ',
      },
      {
        title: '3. ใครเห็นข้อมูลของคุณ',
        items: [
          'ทุกคน: ประกาศที่เผยแพร่ ชื่อผู้ลงประกาศ และหน้าโปรไฟล์ของนายหน้า',
          'เจ้าของประกาศ: ชื่อ อีเมล เบอร์โทร และข้อความที่คุณกรอกตอนติดต่อ',
          'คู่สนทนา: ชื่อ รูป และข้อความในแชทห้องนั้น',
          'โรงแรม BFhotel: ข้อมูลผู้เข้าพัก สลิป และบัญชีรับเงินคืน เมื่อคุณจองห้อง สลิปและเลขบัญชีไม่ได้เก็บไว้ที่ BF-property',
          'ทีมงาน: ข้อมูลที่ต้องใช้ตรวจประกาศ คำขอเป็นนายหน้า เรื่องร้องเรียน และสลิปค่าดันประกาศ',
          'ผู้ให้บริการที่ทำให้ระบบทำงาน: ผู้ส่งอีเมล ผู้ส่งการแจ้งเตือนของเบราว์เซอร์หรือมือถือ และผู้ให้บริการแผนที่กับวิดีโอที่ฝังในหน้าเว็บ',
        ],
      },
      {
        title: '4. เก็บไว้นานแค่ไหน',
        body: 'เราเก็บข้อมูลไว้ตลอดเวลาที่คุณมีบัญชี เมื่อคุณลบบัญชี ข้อมูลส่วนตัวจะถูกลบออกจากระบบทันที และหายจากไฟล์สำรองเมื่อครบรอบลบไฟล์สำรอง',
      },
      {
        title: '5. สิทธิ์ของคุณ',
        body: 'คุณดูและแก้ข้อมูลได้ที่หน้าบัญชีของฉัน เลิกรับจดหมายข่าวได้จากลิงก์ในทุกฉบับ ปิดแจ้งเตือนได้ที่หน้าการแจ้งเตือน และลบบัญชีได้ด้วยตัวเอง ถ้าต้องการสำเนาข้อมูลหรือมีคำถาม ติดต่อเราได้ตามช่องทางท้ายเว็บ',
      },
    ],
  },
  en: {
    updated: 'Last updated 31 December 2026. It covers the BF-property website and app.',
    sections: [
      {
        title: '1. What we keep',
        items: [
          'Account: your email, name and a one-way hash of your password. Phone, gender, birthday, photo and bio only if you fill them in.',
          'Listings: the details, address, map position, photos and contact email you enter.',
          'Contact: messages, photos and places you send in chats, inquiries and viewing appointments.',
          'Payments: the slip you send when you buy a boost.',
          'Use: favorites, saved searches, your last sign-in and security records such as failed sign-ins.',
          'Your device: an address for push alerts, once you turn alerts on there.',
          'Cookies: they remember your sign-in, language, currency and theme.',
        ],
      },
      {
        title: '2. What we use it for',
        body: 'To show listings, let buyers and sellers reach each other, tell you about things that concern you, book rooms, review listings and reports, and stop misuse. The newsletter goes only to people who confirmed it.',
      },
      {
        title: '3. Who sees it',
        items: [
          'Everyone: published listings, the name of the person who posted them, and agent profiles.',
          'A listing owner: the name, email, phone and message you enter when you contact them.',
          'The person you chat with: your name, photo and the messages in that chat.',
          'BFhotel: guest details, transfer slip and refund account when you book a room. BF-property does not keep the slip or the account number.',
          'Our staff: what they need to review listings, agent applications, reports and slips for boosts.',
          'Services that make this work: the mail provider, the push service of your browser or phone, and the providers of maps and videos shown on a page.',
        ],
      },
      {
        title: '4. How long we keep it',
        body: 'For as long as you have an account. When you delete it, your personal details leave the system at once, and leave the backups when those are next cleared.',
      },
      {
        title: '5. Your rights',
        body: 'See and change your details on your profile page, leave the newsletter with the link in every issue, turn alerts off on the notifications page, and delete your account yourself. For a copy of your data or a question, use the contact details at the bottom of the site.',
      },
    ],
  },
  zh: {
    updated: '最后更新：2026年12月31日。适用于 BF-property 网站和应用。',
    sections: [
      {
        title: '1. 我们保存的信息',
        items: [
          '账号：邮箱、姓名和不可逆加密的密码。电话、性别、生日、头像和简介仅在您填写时保存。',
          '房源：您填写的详情、地址、地图位置、照片和联系邮箱。',
          '联系记录：聊天中的消息、照片和位置，以及咨询和预约看房。',
          '付款：购买置顶时上传的转账凭证。',
          '使用记录：收藏、已保存的搜索、上次登录时间，以及登录失败等安全记录。',
          '您的设备：在该设备开启通知后，保存用于发送通知的地址。',
          'Cookie：用于记住登录状态、语言、货币和主题。',
        ],
      },
      {
        title: '2. 使用目的',
        body: '用于展示房源、让买卖双方互相联系、通知与您有关的事项、预订客房、审核房源和举报，以及防止滥用。新闻邮件只发送给已确认订阅的用户。',
      },
      {
        title: '3. 谁能看到',
        items: [
          '所有人：已发布的房源、发布者姓名和经纪人主页。',
          '房源业主：您联系对方时填写的姓名、邮箱、电话和留言。',
          '聊天对象：您的姓名、头像和该聊天中的消息。',
          'BFhotel 酒店：您订房时的入住信息、转账凭证和退款账户。BF-property 不保存凭证和账号。',
          '工作人员：审核房源、经纪人申请、举报和置顶付款凭证所需的信息。',
          '支持本服务的供应商：邮件服务商、浏览器或手机的通知服务，以及页面中地图和视频的提供商。',
        ],
      },
      {
        title: '4. 保存多久',
        body: '在您拥有账号期间保存。删除账号后，个人信息会立即从系统中删除，并在备份下次清理时从备份中删除。',
      },
      {
        title: '5. 您的权利',
        body: '您可以在个人资料页查看和修改信息，通过每封新闻邮件中的链接退订，在通知页面关闭通知，并自行删除账号。如需数据副本或有疑问，请使用网站底部的联系方式。',
      },
    ],
  },
};

/** What happens to an account's data. backend: services/account_service.rs */
export const ACCOUNT_DELETION: Record<Locale, TextSection[]> = {
  th: [
    {
      title: 'ลบทันที',
      items: [
        'ชื่อ อีเมล เบอร์โทร รูป วันเกิด เพศ และรหัสผ่าน',
        'รายการโปรด การค้นหาที่บันทึกไว้ การแจ้งเตือน และรายชื่อลูกค้าใน CRM',
        'ประกาศทั้งหมดของคุณ พร้อมรูปและที่อยู่ ถ้าคุณเป็นเจ้าของบริษัทนายหน้า ทีมจะถูกยุบด้วย',
      ],
    },
    {
      title: 'ยังอยู่ โดยไม่มีชื่อของคุณ',
      items: [
        'ข้อความที่คุณส่งให้คนอื่นไปแล้ว อีกฝ่ายยังอ่านได้ในแชทของเขา',
        'รีวิวที่คุณเขียนให้นายหน้า',
        'การจองโรงแรม ถ้าไม่ต้องการเข้าพัก ให้ยกเลิกการจองก่อนลบบัญชี',
      ],
    },
  ],
  en: [
    {
      title: 'Deleted at once',
      items: [
        'Your name, email, phone, photo, birthday, gender and password',
        'Favorites, saved searches, notifications and the customers in your CRM',
        'All your listings with their photos and addresses. If you own an agency, its team ends too.',
      ],
    },
    {
      title: 'Kept, without your name',
      items: [
        'Messages you already sent. The other person can still read them in their chat.',
        'Reviews you wrote about agents',
        'Hotel bookings. If you no longer want to stay, cancel before you delete the account.',
      ],
    },
  ],
  zh: [
    {
      title: '立即删除',
      items: [
        '姓名、邮箱、电话、头像、生日、性别和密码',
        '收藏、已保存的搜索、通知和 CRM 中的客户',
        '您的所有房源及其照片和地址。如果您是中介公司所有者，团队也会解散。',
      ],
    },
    {
      title: '保留，但不显示您的姓名',
      items: [
        '您已发送的消息，对方仍可在聊天中查看',
        '您对经纪人的评价',
        '酒店预订。如果不再入住，请先取消预订再删除账号。',
      ],
    },
  ],
};
