import { SetMetadata } from '@nestjs/common';
import { Ability } from '../authorization/ability.js';

export const ABILITY_KEY = 'required_ability';
export const RequireAbility = (ability: Ability) =>
  SetMetadata(ABILITY_KEY, ability);
