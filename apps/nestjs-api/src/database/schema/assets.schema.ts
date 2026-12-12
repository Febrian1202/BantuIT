import {
  timestamp,
  date,
  pgTable,
  text,
  uuid,
  varchar,
  index,
} from 'drizzle-orm/pg-core';
import { v7 as uuidv7 } from 'uuid';
import { users } from './users.schema.js';

export const assets = pgTable(
  'assets',
  {
    id: uuid('id')
      .primaryKey()
      .$defaultFn(() => uuidv7()),
    assetTag: varchar('asset_tag', { length: 50 }).notNull().unique(),
    name: varchar('name', { length: 150 }).notNull(),
    category: varchar('category', { length: 50 }).notNull(),
    brand: varchar('brand', { length: 50 }),
    model: varchar('model', { length: 50 }),
    serialNumber: varchar('serial_number', { length: 100 }).unique(),
    purchaseDate: date('purchase_date'),
    status: varchar('status', { length: 30 }).default('available').notNull(),
    notes: text('notes'),
    createdAt: timestamp('created_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    updatedAt: timestamp('updated_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    deletedAt: timestamp('deleted_at', { withTimezone: true }),
  },
  (table) => [
    index('idx_assets_name').on(table.name),
    index('idx_assets_category').on(table.category),
    index('idx_assets_purchase_date').on(table.purchaseDate),
  ],
);

export const assetAssignments = pgTable(
  'asset_assignments',
  {
    id: uuid('id')
      .primaryKey()
      .$defaultFn(() => uuidv7()),
    assetId: uuid('asset_id')
      .notNull()
      .references(() => assets.id, { onDelete: 'cascade' }),
    userId: uuid('user_id')
      .notNull()
      .references(() => users.id, { onDelete: 'restrict' }),
    assignedAt: timestamp('assigned_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    releasedAt: timestamp('released_at', { withTimezone: true }),
    notes: text('notes'),
    createdAt: timestamp('created_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    updatedAt: timestamp('updated_at', { withTimezone: true })
      .defaultNow()
      .notNull(),
    deletedAt: timestamp('deleted_at', { withTimezone: true }),
  },
  (table) => [
    index('idx_asset_assignments_active').on(table.assetId, table.releasedAt),
    index('idx_asset_assignments_user_active').on(
      table.userId,
      table.releasedAt,
    ),
  ],
);

export const assetHistories = pgTable('asset_histories', {
  id: uuid('id')
    .primaryKey()
    .$defaultFn(() => uuidv7()),
  assetId: uuid('asset_id')
    .notNull()
    .references(() => assets.id, { onDelete: 'cascade' }),
  userId: uuid('user_id').references(() => users.id, { onDelete: 'set null' }),
  action: varchar('action', { length: 50 }).notNull(),
  description: text('description'),
  actionAt: timestamp('action_at', { withTimezone: true })
    .defaultNow()
    .notNull(),
  createdAt: timestamp('created_at', { withTimezone: true })
    .defaultNow()
    .notNull(),
});
