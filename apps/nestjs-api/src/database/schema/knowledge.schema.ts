import {
  index,
  integer,
  pgTable,
  text,
  timestamp,
  uuid,
  varchar,
} from 'drizzle-orm/pg-core';
import { v7 as uuidv7 } from 'uuid';
import { knowledgeCategories } from './master.schema.js';
import { users } from './users.schema.js';

export const knowledgeArticles = pgTable(
  'knowledge_articles',
  {
    id: uuid('id')
      .primaryKey()
      .$defaultFn(() => uuidv7()),
    categoryId: integer('category_id')
      .notNull()
      .references(() => knowledgeCategories.id, { onDelete: 'restrict' }),
    authorId: uuid('author_id')
      .notNull()
      .references(() => users.id, { onDelete: 'restrict' }),
    title: varchar('title', { length: 200 }).notNull().unique(),
    slug: varchar('slug', { length: 255 }).notNull().unique(),
    content: text('content').notNull(),
    status: varchar('status', { length: 20 }).notNull().default('draft'),
    viewCount: integer('view_count').notNull().default(0),
    publishedAt: timestamp('published_at', { withTimezone: true }),
    createdAt: timestamp('created_at', { withTimezone: true })
      .notNull()
      .defaultNow(),
    updatedAt: timestamp('updated_at', { withTimezone: true })
      .notNull()
      .defaultNow(),
    deletedAt: timestamp('deleted_at', { withTimezone: true }),
  },
  (table) => [
    index('idx_kb_title').on(table.title),
    index('idx_kb_category').on(table.categoryId),
    index('idx_kb_author').on(table.authorId),
    index('idx_kb_views').on(table.viewCount),
  ],
);
