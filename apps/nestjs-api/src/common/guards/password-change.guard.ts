import {
  CanActivate,
  ExecutionContext,
  ForbiddenException,
  Injectable,
} from '@nestjs/common';
import { AuthUserPayload } from './auth.guard.js';

const ALLOWED_WHEN_MUST_CHANGE = new Set([
  'GET /api/me',
  'PUT /api/me/password',
  'POST /api/logout',
]);

@Injectable()
export class PasswordChangedGuard implements CanActivate {
  canActivate(context: ExecutionContext): boolean {
    const req = context.switchToHttp().getRequest();
    const user: AuthUserPayload | undefined = req.user;
    if (!user || !user.mustChangePassword) return true;

    const routeSignature = `${req.method} ${req.route?.path ?? req.path}`;
    if (ALLOWED_WHEN_MUST_CHANGE.has(routeSignature)) {
      return true;
    }

    throw new ForbiddenException(
      'You must change your temporary password before continuing.',
    );
  }
}
