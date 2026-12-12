import 'dotenv/config';
import { drizzle } from 'drizzle-orm/node-postgres';
import { Pool } from 'pg';
import * as schema from './schema/index.js';
import { sql } from 'drizzle-orm';
import * as argon2 from 'argon2';

async function main() {
  const pool = new Pool({ connectionString: process.env.DATABASE_URL });
  const db = drizzle(pool, { schema });

  console.log('Seeding master data ...');

  await db
    .insert(schema.roles)
    .values([
      {
        id: 1,
        name: schema.RoleName.Admin,
        description: 'Akses penuh ke seluruh sistem',
      },
      {
        id: 2,
        name: schema.RoleName.Manager,
        description: 'Akses manajemen dan laporan',
      },
      {
        id: 3,
        name: schema.RoleName.Technician,
        description: 'Penyelesai tiket bisnis',
      },
      {
        id: 4,
        name: schema.RoleName.Employee,
        description: 'Karyawan pemohon tiket.',
      },
    ])
    .onConflictDoNothing();

  await db
    .insert(schema.ticketStatuses)
    .values([
      {
        id: schema.TicketStatusId.OPEN,
        name: schema.TicketStatusName.OPEN,
        description: 'Tiket baru, belum ada teknisi',
        isClosed: false,
        isFinal: false,
      },
      {
        id: schema.TicketStatusId.ASSIGNED,
        name: schema.TicketStatusName.ASSIGNED,
        description: 'Tiket telah ditugaskan ke teknisi',
        isClosed: false,
        isFinal: false,
      },
      {
        id: schema.TicketStatusId.IN_PROGRESS,
        name: schema.TicketStatusName.IN_PROGRESS,
        description: 'Tiket sedang dikerjakan',
        isClosed: false,
        isFinal: false,
      },
      {
        id: schema.TicketStatusId.RESOLVED,
        name: schema.TicketStatusName.RESOLVED,
        description: 'Tiket selesai dikerjakan, menunggu konfirmasi',
        isClosed: true,
        isFinal: false,
      },
      {
        id: schema.TicketStatusId.CLOSED,
        name: schema.TicketStatusName.CLOSED,
        description: 'Tiket selesai dan terkonfirmasi (final)',
        isClosed: true,
        isFinal: true,
      },
    ])
    .onConflictDoNothing();

  await db
    .insert(schema.departments)
    .values([
      {
        id: 1,
        name: 'Information Technology',
        description: 'Divisi IT & Infrastruktur',
      },
      { id: 2, name: 'Finance & Accounting', description: 'Divisi Keuangan' },
      { id: 3, name: 'Human Resources', description: 'Divisi SDM' },
      { id: 4, name: 'Operations', description: 'Divisi Operasional' },
      { id: 5, name: 'Marketing & Sales', description: 'Divisi Pemasaran' },
    ])
    .onConflictDoNothing();

  await db
    .insert(schema.knowledgeCategories)
    .values([
      {
        id: 1,
        name: 'Hardware Troubleshooting',
        description: 'Panduan perangkat keras',
      },
      {
        id: 2,
        name: 'Network & Connectivity',
        description: 'Panduan jaringan & VPN',
      },
      { id: 3, name: 'Software & OS', description: 'Panduan software & OS' },
      {
        id: 4,
        name: 'Access & Account',
        description: 'Panduan akun & hak akses',
      },
      {
        id: 5,
        name: 'Office Facility',
        description: 'Panduan akun & hak akses',
      },
    ])
    .onConflictDoNothing();

  // Sync serial
  await db.execute(
    sql`SELECT setval('roles_id_seq', (SELECT COALESCE(MAX(id), 1) FROM roles))`,
  );
  await db.execute(
    sql`SELECT setval('ticket_statuses_id_seq', (SELECT COALESCE(MAX(id), 1) FROM ticket_statuses))`,
  );
  await db.execute(
    sql`SELECT setval('ticket_priorities_id_seq', (SELECT COALESCE(MAX(id), 1) FROM ticket_priorities))`,
  );
  await db.execute(
    sql`SELECT setval('departments_id_seq', (SELECT COALESCE(MAX(id), 1) FROM departments))`,
  );
  await db.execute(
    sql`SELECT setval('knowledge_categories_id_seq', (SELECT COALESCE(MAX(id), 1) FROM knowledge_categories))`,
  );

  // Seed akun demo 4 role
  const hashesPassword = await argon2.hash('password123');
  const demoUsers = [
    {
      email: 'admin@bantuit.test',
      fullName: 'Budi Admin',
      roleId: 1,
      departmentId: 1,
    },
    {
      email: 'manager@bantuit.test',
      fullName: 'Siti Manager',
      roleId: 2,
      departmentId: 1,
    },
    {
      email: 'tech@bantuit.test',
      fullName: 'Raka Teknisi',
      roleId: 3,
      departmentId: 1,
    },
    {
      email: 'employee@bantuit.test',
      fullName: 'Andi Karyawan',
      roleId: 4,
      departmentId: 2,
    },
  ];

  for (const u of demoUsers) {
    const [inserted] = await db
      .insert(schema.users)
      .values({ ...u, password: hashesPassword, status: 'active' })
      .onConflictDoNothing()
      .returning({ id: schema.users.id });

    if (inserted) {
      const seqRes = await db.execute<{ val: string }>(
        sql`SELECT nextval('employee_code_seq') AS val`,
      );
      const code = `EMP-${String(seqRes.rows[0].val).padStart(4, '0')}`;
      await db.insert(schema.employeeProfiles).values({
        userId: inserted.id,
        employeeCode: code,
      });
    }
  }

  console.log('Seed selesai!');
  await pool.end();
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
