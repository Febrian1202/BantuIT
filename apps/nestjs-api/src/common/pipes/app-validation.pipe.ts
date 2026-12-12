import { ValidationError, ValidationPipe } from '@nestjs/common';
import { DomainValidationException } from '../exceptions/domain.exceptions.js';

export function createAppValidationPipe(): ValidationPipe {
  return new ValidationPipe({
    whitelist: true,
    forbidNonWhitelisted: false,
    transform: true,
    exceptionFactory: (validationErrors: ValidationError[]) => {
      const errors: Record<string, string[]> = {};
      for (const err of validationErrors) {
        if (err.constraints) {
          errors[err.property] = Object.values(err.constraints);
        }
      }
      return new DomainValidationException(errors);
    },
  });
}
