import {
  pgSequence,
  pgTable,
  text,
  uuid,
  varchar,
  integer,
  timestamp,
  boolean,
  bigint,
  index,
} from 'drizzle-orm/pg-core';
import { v7 as uuidv7 } from 'uuid';
import {
  departments,
  ticketCategories,
  ticketPriorities,
  ticketStatuses,
} from './master.schema.js';
import { users } from './users.schema.js';
import { assets } from './assets.schema.js';

export const ticketNumberSeq = pgSequence('ticket_number_seq', {
  startWith: 1,
});

export const tickets = pgTable(
  'tickets',
  {
    id: uuid('id')
      .primaryKey()
      .$defaultFn(() => uuidv7()),
    ticketNumber: varchar('ticket_number', { length: 50 }).notNull().unique(),
    title: varchar('title', { length: 200 }).notNull(),
    description: text().notNull(),
    categoryId: integer('category_id')
      .notNull()
      .references(() => ticketCategories.id, { onDelete: 'restrict' }),
    priorityId: integer('priority_id')
      .notNull()
      .references(() => ticketPriorities.id),
    statusId: integer('status_id')
      .notNull()
      .references(() => ticketStatuses.id, { onDelete: 'restrict' }),
    reporterId: uuid('reporter_id')
      .notNull()
      .references(() => users.id, { onDelete: 'restrict' }),
    technicianId: uuid('technician_id').references(() => users.id, {
      onDelete: 'set null',
    }),
    departmentId: integer('department_id').references(() => departments.id, {
      onDelete: 'set null',
    }),
    assetId: uuid('asset_id').references(() => assets.id, {
      onDelete: 'set null',
    }),
    slaDurationMinutes: integer('sla_duration_minutes').notNull(),
    slaDeadline: timestamp('sla_deadline', { withTimezone: true }),
    slaBreached: boolean('sla_breached').notNull().default(false),
    slaBreachedAt: timestamp('sla_breached_at', { withTimezone: true }),
    resolvedAt: timestamp('resolved_at', { withTimezone: true }),
    closedAt: timestamp('closed_at', { withTimezone: true }),
    createdAt: timestamp('created_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    updatedAt: timestamp('updated_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    deletedAt: timestamp('deleted_at', { withTimezone: true }),
  },
  (table) => [
    index('idx_tickets_title').on(table.title),
    index('idx_tickets_created_at').on(table.createdAt),
    index('idx_tickets_resolved_at').on(table.resolvedAt),
    index('idx_tickets_sla_scan').on(table.slaBreached, table.slaDeadline),
  ],
);

export const ticketComments = pgTable(
  'ticket_comments',
  {
    id: uuid('id')
      .primaryKey()
      .$defaultFn(() => uuidv7()),
    ticketId: uuid('ticket_id')
      .notNull()
      .references(() => tickets.id, { onDelete: 'restrict' }),
    userId: uuid('user_id')
      .notNull()
      .references(() => users.id, { onDelete: 'restrict' }),
    body: text('body').notNull(),
    createdAt: timestamp('created_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    updatedAt: timestamp('updated_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    deletedAt: timestamp('deleted_at', { withTimezone: true }),
  },
  (table) => [
    index('idx_ticket_comments_created_at').on(table.ticketId, table.createdAt),
  ],
);

export const ticketAttachments = pgTable('ticket_attachments', {
  id: uuid('id')
    .primaryKey()
    .$defaultFn(() => uuidv7()),
  ticketId: uuid('ticket_id')
    .notNull()
    .references(() => tickets.id, { onDelete: 'restrict' }),
  uploadedBy: uuid('uploaded_by')
    .notNull()
    .references(() => users.id, { onDelete: 'restrict' }),
  originalFilename: varchar('original_filename', { length: 255 }).notNull(),
  storedFilename: varchar('stored_filename', { length: 255 }).notNull(),
  mimeType: varchar('mime_type', { length: 100 }).notNull(),
  fileSize: bigint('file_size', { mode: 'number' }).notNull(),
  storagePath: varchar('storage_path', { length: 500 }).notNull(),
  createdAt: timestamp('created_at', { withTimezone: true })
    .defaultNow()
    .notNull(),
});

export const ticketHistories = pgTable(
  'ticket_histories',
  {
    id: uuid('id')
      .primaryKey()
      .$defaultFn(() => uuidv7()),
    ticketId: uuid('ticket_id')
      .notNull()
      .references(() => tickets.id, { onDelete: 'restrict' }),
    userId: uuid('user_id')
      .notNull()
      .references(() => users.id, { onDelete: 'restrict' }),
    fieldChange: varchar('field_change', { length: 100 }).notNull(),
    oldValue: text('old_value'),
    newValue: text('new_value'),
    createdAt: timestamp('created_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
  },
  (table) => [
    index('idx_ticket_histories_ticket_created').on(
      table.ticketId,
      table.createdAt,
    ),
  ],
);
