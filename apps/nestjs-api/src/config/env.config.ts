export interface AppEnv {
  NODE_ENV: 'development' | 'production' | 'test';
  PORT: number;
  DATABASE_URL: string;
  UPLOAD_DIR: string;
  MAX_FILE_SIZE_BYTES: number;
  APP_VERSION: string;
  CORS_ORIGIN: string;
}

export function validateEnv(config: Record<string, unknown>): AppEnv {
  if (!config.DATABASE_URL || typeof config.DATABASE_URL !== 'string') {
    throw new Error('DATABASE_URL wajib diisi di env.');
  }
  return {
    NODE_ENV: (config.NODE_ENV as AppEnv['NODE_ENV']) || 'development',
    PORT: Number(config.PORT) || 8080,
    DATABASE_URL: config.DATABASE_URL,
    UPLOAD_DIR: (config.UPLOAD_DIR as string) || './storage/uploads',
    MAX_FILE_SIZE_BYTES: Number(config.MAX_FILE_SIZE_BYTES) || 5 * 1024 * 1024,
    APP_VERSION: (config.APP_VERSION as string) || '1.0.0-nest',
    CORS_ORIGIN: (config.CORS_ORIGIN as string) || 'http://localhost:3000',
  };
}
