import { RoleName } from '../../database/schema/enums.js';

export enum Ability {
  // Auth dan Profile
  AuthLogin = 'auth.login',
  AuthLogout = 'auth.logout',
  ProfileViewOwn = 'profile.view-own',
  ProfileChangePassword = 'profile.change-password',
  DashboardEmployee = 'dashboard.employee',
  DashboardTechnician = 'dashboard.technician',
  DashboardManager = 'dashboard.manager',
  DashboardAdmin = 'dashboard.admin',
  AnalythicsTechnicianPerformance = 'analytics.technician-performance',

  // Administrasi
  UserViewAny = 'user.viewAny',
  UserView = 'user.view',
  UserCreate = 'user.create',
  UserUpdate = 'user.update',
  UserDelete = 'user.delete',
  UserActivate = 'user.activate',
  UserDeactivate = 'user.deactivate',
  UserResetPassword = 'user.reset-password',
  UserLookup = 'user.lookup',
  TechnicianList = 'technician.list',
  DepartmentViewAny = 'department.viewAny',
  DepartmentManage = 'department.manage',
  TicketCategoryViewAny = 'ticket-category.viewAny',
  TicketCategoryManage = 'ticket-category.manage',
  TicketPriorityViewAny = 'ticket-priority.viewAny',
  TicketPriorityManage = 'ticket-priority.manage',
  TicketStatusViewAny = 'ticket-status.viewAny',
  KnowledgeCategoryViewAny = 'knowledge-category.viewAny',
  KnowledgeCategoryManage = 'knowledge-category.manage',
  AuditLogViewAny = 'audit-log.viewAny',
  AuditLogView = 'audit-log.view',

  // Notifikasi
  NotificationViewAny = 'notification.viewAny',
  NotificationMarkAsRead = 'notification.markAsRead',
  NotificationMarkAllAsRead = 'notification.markAllAsRead',

  // Ticket
  TicketViewAny = 'ticket.viewAny',
  TicketView = 'ticket.view',
  TicketCreate = 'ticket.create',
  TicketUpdate = 'ticket.update',
  TicketDelete = 'ticket.delete',
  TicketAssign = 'ticket.assign',
  TicketUnassign = 'ticket.unassign',
  TicketChangeStatus = 'ticket.changeStatus',
  TicketSelfAssign = 'ticket.selfAssign',
  TicketChangePriority = 'ticket.changePriority',
  TicketComment = 'ticket.comment',
  TicketCommentUpdate = 'ticket.commentUpdate',
  TicketCommentDelete = 'ticket.commentDelete',
  TicketViewHistory = 'ticket.viewHistory',
  TicketAttach = 'ticket.attach',

  // Attachment
  AttachmentView = 'attachment.view',
  AttachmentDownload = 'attachment.download',
  AttachmentCreate = 'attachment.create',
  AttachmentDelete = 'attachment.delete',

  // Asset
  AssetViewAny = 'asset.viewAny',
  AssetView = 'asset.view',
  AssetViewOwn = 'asset.viewOwn',
  AssetViewAssignable = 'asset.viewAssignable',
  AssetCreate = 'asset.create',
  AssetUpdate = 'asset.update',
  AssetDelete = 'asset.delete',
  AssetAssign = 'asset.assign',
  AssetRelease = 'asset.release',
  AssetViewHistory = 'asset.viewHistory',

  // Article
  ArticleViewAny = 'article.viewAny',
  ArticleView = 'article.view',
  ArticleCreate = 'article.create',
  ArticleUpdate = 'article.update',
  ArticlePublish = 'article.publish',
  ArticleUnpublish = 'article.unpublish',
  ArticleDelete = 'article.delete',
}

export const ADMIN_GATE_EXCEPTION = new Set([
  Ability.NotificationViewAny,
  Ability.NotificationMarkAsRead,
  Ability.NotificationMarkAllAsRead,
  Ability.UserDelete,
  Ability.UserDeactivate,
]);

export const ROLE_ABILITY: Partial<Record<Ability, RoleName[]>> = {
  // -- Autentikasi dan Profil --
  [Ability.AuthLogin]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.AuthLogout]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.ProfileViewOwn]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.ProfileChangePassword]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  // -- Dashboard --
  [Ability.DashboardEmployee]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.DashboardTechnician]: [
    RoleName.Admin,
    RoleName.Technician,
    RoleName.Manager,
  ],
  [Ability.DashboardManager]: [RoleName.Admin, RoleName.Manager],
  [Ability.DashboardAdmin]: [RoleName.Admin],
  [Ability.AnalythicsTechnicianPerformance]: [RoleName.Admin, RoleName.Manager],
  // -- Administrasi --
  // - User
  [Ability.UserViewAny]: [RoleName.Admin],
  [Ability.UserView]: [RoleName.Admin],
  [Ability.UserCreate]: [RoleName.Admin],
  [Ability.UserUpdate]: [RoleName.Admin],
  [Ability.UserDelete]: [RoleName.Admin],
  [Ability.UserActivate]: [RoleName.Admin],
  [Ability.UserDeactivate]: [RoleName.Admin],
  [Ability.UserResetPassword]: [RoleName.Admin],
  [Ability.UserLookup]: [RoleName.Admin, RoleName.Manager, RoleName.Technician],
  [Ability.TechnicianList]: [RoleName.Admin, RoleName.Manager],
  // - Department
  [Ability.DepartmentViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.DepartmentManage]: [RoleName.Admin],
  // - Ticket
  [Ability.TicketCategoryViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketCategoryManage]: [RoleName.Admin],
  [Ability.TicketPriorityViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketPriorityManage]: [RoleName.Admin],
  [Ability.TicketStatusViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  // - Knowledge
  [Ability.KnowledgeCategoryViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.KnowledgeCategoryManage]: [RoleName.Admin],
  // - Audit Log
  [Ability.AuditLogView]: [RoleName.Admin, RoleName.Manager],
  [Ability.AuditLogViewAny]: [RoleName.Admin, RoleName.Manager],
};

export const POLICY_ABILITIES: Partial<Record<Ability, RoleName[]>> = {
  // Ticket (13 Abilities)
  [Ability.TicketViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketView]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketCreate]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketUpdate]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketDelete]: [RoleName.Admin],
  [Ability.TicketAssign]: [RoleName.Admin, RoleName.Manager],
  [Ability.TicketUnassign]: [RoleName.Admin, RoleName.Manager],
  [Ability.TicketChangeStatus]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketSelfAssign]: [RoleName.Admin, RoleName.Technician],
  [Ability.TicketChangePriority]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.TicketComment]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketCommentUpdate]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketCommentDelete]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketViewHistory]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.TicketAttach]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  // Attachment (Abilities)
  [Ability.AttachmentView]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.AttachmentCreate]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.AttachmentDownload]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.AttachmentDelete]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  // Asset (10 Abilities)
  [Ability.AssetViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.AssetView]: [RoleName.Admin, RoleName.Manager, RoleName.Technician],
  [Ability.AssetViewOwn]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.AssetViewAssignable]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.AssetCreate]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.AssetUpdate]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.AssetDelete]: [RoleName.Admin, RoleName.Manager],
  [Ability.AssetAssign]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.AssetRelease]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.AssetViewHistory]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  // Article (7 Abilities)
  [Ability.ArticleViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.ArticleView]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.ArticleCreate]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.ArticleUpdate]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.ArticlePublish]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.ArticleUnpublish]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  [Ability.ArticleDelete]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
  ],
  // Notification (3 Abilities)

  [Ability.NotificationViewAny]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.NotificationMarkAsRead]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
  [Ability.NotificationMarkAllAsRead]: [
    RoleName.Admin,
    RoleName.Manager,
    RoleName.Technician,
    RoleName.Employee,
  ],
};

export function canRolePerform(role: RoleName, ability: Ability): boolean {
  if (role === RoleName.Admin && !ADMIN_GATE_EXCEPTION.has(ability)) {
    return true;
  }

  if (ROLE_ABILITY[ability]?.includes(role)) {
    return true;
  }

  return POLICY_ABILITIES[ability]?.includes(role) ?? false;
}

export function permissionsFor(role: RoleName): Ability[] {
  const permissions: Ability[] = [];

  for (const [ability, roles] of Object.entries(ROLE_ABILITY)) {
    if (roles?.includes(role)) {
      permissions.push(ability as Ability);
    }
  }

  for (const [ability, roles] of Object.entries(POLICY_ABILITIES)) {
    if (roles?.includes(role)) {
      permissions.push(ability as Ability);
    }
  }

  return permissions;
}
