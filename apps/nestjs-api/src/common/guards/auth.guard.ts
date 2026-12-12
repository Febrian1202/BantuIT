import {
  CanActivate,
  ExecutionContext,
  Inject,
  Injectable,
  UnauthorizedException,
} from '@nestjs/common';
import { Reflector } from '@nestjs/core';
import { DRIZZLE, type DrizzleDB } from '../../database/database.module.js';
import { IS_PUBLIC } from '../decorators/public.decorator.js';
import { createHash } from 'crypto';
import {
  personalAccessTokens,
  users,
} from '../../database/schema/users.schema.js';
import { roles } from '../../database/schema/master.schema.js';
import { and, eq, gt, isNull, or } from 'drizzle-orm';

export interface AuthUserPayload {
  id: string;
  email: string;
  fullName: string;
  roleId: number;
  roleName: string;
  departmentId: number | null;
  status: string;
  mustChangePassword: boolean;
  tokenId: string;
}

@Injectable()
export class AuthGuard implements CanActivate {
  constructor(
    private readonly reflector: Reflector,
    @Inject(DRIZZLE) private readonly db: DrizzleDB,
  ) {}

  async canActivate(context: ExecutionContext): Promise<boolean> {
    const isPublic = this.reflector.getAllAndOverride<boolean>(IS_PUBLIC, [
      context.getHandler(),
      context.getClass(),
    ]);
    if (isPublic) return true;

    const req = context.switchToHttp().getRequest();
    const authHeader: string | undefined = req.headers['authorization'];
    if (!authHeader?.startsWith('Bearer ')) {
      throw new UnauthorizedException('Unauthenticated.');
    }

    const plainToken = authHeader.slice(7).trim();
    const tokenHash = createHash('sha256').update(plainToken).digest('hex');

    const [row] = await this.db
      .select({
        tokenId: personalAccessTokens.id,
        id: users.id,
        email: users.email,
        fullName: users.fullName,
        roleId: users.roleId,
        roleName: roles.name,
        departmentId: users.departmentId,
        status: users.status,
        mustChangePassword: users.mustChangePassword,
      })
      .from(personalAccessTokens)
      .innerJoin(users, eq(personalAccessTokens.tokenableId, users.id))
      .innerJoin(roles, eq(users.roleId, roles.id))
      .where(
        and(
          eq(personalAccessTokens.token, tokenHash),
          isNull(users.deletedAt),
          or(
            isNull(personalAccessTokens.expiresAt),
            gt(personalAccessTokens.expiresAt, new Date()),
          ),
        ),
      )
      .limit(1);

    if (!row || row.status !== 'active') {
      throw new UnauthorizedException('Unauthenticated.');
    }

    req.user = row satisfies AuthUserPayload;
    return true;
  }
}
