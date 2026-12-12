export enum RoleName {
  Admin = 'administrator',
  Manager = 'manager',
  Technician = 'technician',
  Employee = 'employee',
}

export enum TicketStatusId {
  OPEN = 1,
  ASSIGNED = 2,
  IN_PROGRESS = 3,
  RESOLVED = 4,
  CLOSED = 5,
}

export enum TicketStatusName {
  OPEN = 'OPEN',
  ASSIGNED = 'ASSIGNED',
  IN_PROGRESS = 'IN_PROGRESS',
  RESOLVED = 'RESOLVED',
  CLOSED = 'CLOSED',
}

export enum AuditModule {
  Ticket = 'ticket',
  Asset = 'asset',
  Article = 'article',
  User = 'user',
  Role = 'role',
  Department = 'department',
  TicketCategory = 'ticket_category',
  TicketPriority = 'ticket_priority',
  Auth = 'auth',
  KnowledgeCategory = 'knowledge_category',
}

export enum AuditAction {
  Create = 'create',
  Update = 'update',
  Delete = 'delete',
  Assign = 'assign',
  Reassign = 'reassign',
  Unassign = 'unassign',
  SelfAssign = 'self_assign',
  StatusChange = 'status_change',
  PriorityChange = 'priority_change',
  Reopen = 'reopen',
  Resolve = 'resolve',
  Close = 'close',
  Cancel = 'cancel',
  Login = 'login',
  Logout = 'logout',
  PasswordReset = 'password_reset',
  SlaBreach = 'sla_breach',
  Release = 'release',
  Publish = 'publish',
  Unpublish = 'unpublish',
  Activate = 'activate',
  Deactivate = 'deactivate',
}

export enum NotificationType {
  TICKET_ASSIGNED = 'TICKET_ASSIGNED',
  TICKET_REASSIGNED = 'TICKET_REASSIGNED',
  TICKET_UNASSIGNED = 'TICKET_UNASSIGNED',
  TICKET_STATUS_CHANGED = 'TICKET_STATUS_CHANGED',
  TICKET_SELF_ASSIGNED = 'TICKET_SELF_ASSIGNED',
  TICKET_REOPENED = 'TICKET_REOPENED',
  TICKET_RESOLVED = 'TICKET_RESOLVED',
  TICKET_CLOSED = 'TICKET_CLOSED',
  TICKET_CANCELLED = 'TICKET_CANCELLED',
  TICKET_COMMENTED = 'TICKET_COMMENTED',
  TICKET_SLA_BREACHED = 'TICKET_SLA_BREACHED',
}
