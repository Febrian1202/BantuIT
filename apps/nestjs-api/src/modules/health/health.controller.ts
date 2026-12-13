import { Controller, Get, Inject } from '@nestjs/common';
import { ResponseMessage } from '../../common/decorators/response-message.decorator.js';
import { Public } from '../../common/decorators/public.decorator.js';
import { DRIZZLE, type DrizzleDB } from '../../database/database.module.js';
import { sql } from 'drizzle-orm';
import { ConfigService } from '@nestjs/config';

@Controller('health')
export class HealthController {
  constructor(@Inject(DRIZZLE) private readonly db: DrizzleDB) {}
  @Get()
  @Public()
  @ResponseMessage('Service is healthy.')
  async health() {
    await this.db.execute(sql`SELECT 1`);
  }
}

@Controller('version')
export class VersionController {
  constructor(private readonly configService: ConfigService) {}
  @Get()
  @Public()
  version() {
    return { version: this.configService.get('APP_VERSION') };
  }
}
