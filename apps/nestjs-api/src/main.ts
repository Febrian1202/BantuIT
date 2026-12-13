import { NestFactory } from '@nestjs/core';
import { AppModule } from './app.module.js';
import { Logger } from 'nestjs-pino';
import { ConfigService } from '@nestjs/config';
import { AppEnv } from './config/env.config.js';
import { createAppValidationPipe } from './common/pipes/app-validation.pipe.js';

async function bootstrap() {
  const app = await NestFactory.create(AppModule, { bufferLogs: true });
  app.useLogger(app.get(Logger));

  const config = app.get(ConfigService<AppEnv, true>);

  app.setGlobalPrefix('/api');
  app.useGlobalPipes(createAppValidationPipe());
  app.enableCors({
    origin: config.get('PORT', { infer: true }),
    credential: true,
  });
  app.enableShutdownHooks();

  const port = config.get('PORT', { infer: true });
  await app.listen(port);
}
await bootstrap();
