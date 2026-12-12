import {
  pgSequence,
  pgTable,
  uuid,
  integer,
  varchar,
  boolean,
  timestamp,
  text,
  date,
  index,
} from 'drizzle-orm/pg-core';
import { v7 as uuidv7 } from 'uuid';
import { departments, roles } from './master.schema.js';

export const employeeCodeSeq = pgSequence('employee_code_seq', {
  startWith: 1,
});

export const users = pgTable(
  'users',
  {
    id: uuid('id')
      .primaryKey()
      .$defaultFn(() => uuidv7()),
    roleId: integer('role_id')
      .notNull()
      .references(() => roles.id),
    departmentId: integer('department_id').references(() => departments.id),
    email: varchar('email', { length: 255 }).notNull().unique(),
    password: varchar('password', { length: 255 }).notNull(),
    fullName: varchar('full_name', { length: 150 }).notNull(),
    status: varchar('status', { length: 20 }).default('active').notNull(),
    mustChangePassword: boolean('must_change_password')
      .default(false)
      .notNull(),
    lastLoginAt: timestamp('last_login_at', { withTimezone: true }),
    createdAt: timestamp('created_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    updatedAt: timestamp('updated_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    deletedAt: timestamp('deleted_at', { withTimezone: true }),
  },
  (table) => [index('idx_users_status').on(table.status)],
);

export const employeeProfiles = pgTable('employee_profiles', {
  id: uuid('id')
    .primaryKey()
    .$defaultFn(() => uuidv7()),
  userId: uuid('user_id')
    .notNull()
    .unique()
    .references(() => users.id, { onDelete: 'cascade' }),
  employeeCode: varchar('employee_code', { length: 50 }).notNull().unique(),
  phone: varchar('phone', { length: 20 }),
  position: varchar('position', { length: 100 }),
  hireDate: date('hire_date'),
  createdAt: timestamp('created_at', { withTimezone: true })
    .defaultNow()
    .notNull(),
  updatedAt: timestamp('updated_at', { withTimezone: true })
    .defaultNow()
    .notNull(),
  deletedAt: timestamp('deleted_at', { withTimezone: true }),
});

export const personalAccessTokens = pgTable('personal_access_tokens', {
  id: uuid('id')
    .primaryKey()
    .$defaultFn(() => uuidv7()),
  tokenableId: uuid('tokenable_id')
    .notNull()
    .references(() => users.id, { onDelete: 'cascade' }),
  name: varchar('name', { length: 255 }).default('auth_token').notNull(),
  token: varchar('token', { length: 64 }).notNull().unique(), // SHA-256 hex
  abilities: text('abilities').default('["*"]').notNull(),
  lastUsedAt: timestamp('last_used_at', { withTimezone: true }),
  expiresAt: timestamp('expires_at', { withTimezone: true }),
  createdAt: timestamp('created_at', { withTimezone: true })
    .defaultNow()
    .notNull(),
  updatedAt: timestamp('updated_at', { withTimezone: true })
    .defaultNow()
    .notNull(),
});
