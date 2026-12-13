import {
  CanActivate,
  ExecutionContext,
  ForbiddenException,
  Injectable,
} from '@nestjs/common';
import { Reflector } from '@nestjs/core';
import { Ability, canRolePerform } from '../authorization/ability.js';
import { ABILITY_KEY } from '../decorators/require-ability.decorator.js';
import { type AuthUserPayload } from './auth.guard.js';
import { RoleName } from '../../database/schema/enums.js';

@Injectable()
export class AbilityGuard implements CanActivate {
  constructor(private readonly reflector: Reflector) {}

  canActivate(context: ExecutionContext): boolean {
    const ability = this.reflector.getAllAndOverride<Ability>(ABILITY_KEY, [
      context.getHandler(),
      context.getClass(),
    ]);

    if (!ability) return true;

    const req = context.switchToHttp().getRequest<{ user?: AuthUserPayload }>();
    if (!req.user || !canRolePerform(req.user.roleName as RoleName, ability)) {
      throw new ForbiddenException(
        'You do not have permission to perform this action.',
      );
    }

    return true;
  }
}
