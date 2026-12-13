import { AuthUserPayload } from '../../../common/guards/auth.guard.js';
import { RoleName, TicketStatusName } from '../../../database/schema/enums.js';

export enum TicketActor {
  Reporter = 'reporter',
  Technician = 'technician',
  AnyTechnician = 'any_technician',
  Manager = 'manager',
  Admin = 'admin',
}

export function resolveTicketActors(
  ticket: { reporterId: string; technicianId: string | null },
  user: AuthUserPayload,
): TicketActor[] {
  const actors: TicketActor[] = [];

  if (user.roleName === RoleName.Admin) actors.push(TicketActor.Admin);
  if (user.roleName === RoleName.Manager) actors.push(TicketActor.Manager);
  if (user.roleName === RoleName.Technician) {
    actors.push(TicketActor.AnyTechnician);
    if (ticket.technicianId === user.id) {
      actors.push(TicketActor.Technician);
    }
  }

  if (ticket.reporterId === user.id && user.roleName === RoleName.Employee) {
    actors.push(TicketActor.Reporter);
  }

  return actors;
}

const TRANSITION_RULES: Partial<
  Record<TicketStatusName, Partial<Record<TicketStatusName, TicketActor[]>>>
> = {
  [TicketStatusName.OPEN]: {
    [TicketStatusName.ASSIGNED]: [TicketActor.Manager, TicketActor.Admin],
    [TicketStatusName.IN_PROGRESS]: [
      TicketActor.Manager,
      TicketActor.Admin,
      TicketActor.AnyTechnician,
    ],
    [TicketStatusName.CLOSED]: [TicketActor.Manager, TicketActor.Admin],
  },
  [TicketStatusName.ASSIGNED]: {
    [TicketStatusName.OPEN]: [TicketActor.Manager, TicketActor.Admin],
    [TicketStatusName.IN_PROGRESS]: [
      TicketActor.Manager,
      TicketActor.Admin,
      TicketActor.Technician,
    ],
    [TicketStatusName.CLOSED]: [TicketActor.Manager, TicketActor.Admin],
  },
  [TicketStatusName.IN_PROGRESS]: {
    [TicketStatusName.ASSIGNED]: [TicketActor.Manager, TicketActor.Admin],
    [TicketStatusName.RESOLVED]: [
      TicketActor.Manager,
      TicketActor.Admin,
      TicketActor.Technician,
    ],
    [TicketStatusName.CLOSED]: [TicketActor.Manager, TicketActor.Admin],
  },
  [TicketStatusName.RESOLVED]: {
    [TicketStatusName.IN_PROGRESS]: [
      TicketActor.Manager,
      TicketActor.Admin,
      TicketActor.Reporter,
      TicketActor.Technician,
    ],
    [TicketStatusName.CLOSED]: [
      TicketActor.Manager,
      TicketActor.Admin,
      TicketActor.Reporter,
    ],
  },
  [TicketStatusName.CLOSED]: {},
};

export function canTransition(
  from: TicketStatusName,
  to: TicketStatusName,
  actors: TicketActor[],
): boolean {
  if (from === to) return false;

  const allowed = TRANSITION_RULES[from]?.[to] ?? [];
  return actors.some((actor) => allowed.includes(actor));
}
