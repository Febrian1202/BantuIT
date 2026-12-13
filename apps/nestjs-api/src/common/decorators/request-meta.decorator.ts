import { createParamDecorator, ExecutionContext } from '@nestjs/common';
import type { Request } from 'express';

export interface RequestMetaInfo {
  ipAddress: string | null;
  userAgent: string | null;
}

export const RequestMeta = createParamDecorator(
  (_data: unknown, ctx: ExecutionContext): RequestMetaInfo => {
    const req = ctx.switchToHttp().getRequest<Request>();

    const forwarded = req.headers['x-forwarded-for'];
    const rawIp = Array.isArray(forwarded)
      ? forwarded[0]
      : forwarded?.split(',')[0]?.trim() || req.ip || null;

    const ipAddress = rawIp ? rawIp.slice(0, 45) : null;
    const userAgent = req.get('user-agent') ?? null;

    return { ipAddress, userAgent };
  },
);
