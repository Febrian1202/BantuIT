import { HttpException, HttpStatus } from '@nestjs/common';

export class DomainValidationException extends HttpException {
  constructor(
    public readonly errors: Record<string, string[]>,
    message = 'The given data was invalid.',
  ) {
    super({ message, errors }, HttpStatus.UNPROCESSABLE_ENTITY);
  }
}

export class ConflictStateException extends HttpException {
  constructor(message: string) {
    super({ message, errors: null }, HttpStatus.CONFLICT);
  }
}
