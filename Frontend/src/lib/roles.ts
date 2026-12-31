import type { Dictionary } from './i18n/dictionaries/th';
import type { UserRole } from './types';

export const USER_ROLES: UserRole[] = ['user', 'agent', 'agency_owner', 'moderator', 'admin'];

type HasRole = { role: string } | null | undefined;

/** Agents and agency owners, whose documents an admin checked, and admins. */
export const isProfessional = (user: HasRole) =>
  user?.role === 'agent' || user?.role === 'agency_owner' || user?.role === 'admin';

/** Staff who review listings and reports. */
export const isStaff = (user: HasRole) => user?.role === 'moderator' || user?.role === 'admin';

export function roleLabel(role: UserRole, dict: Dictionary): string {
  return {
    user: dict.roleMember,
    agent: dict.roleAgent,
    agency_owner: dict.roleAgencyOwner,
    moderator: dict.roleModerator,
    admin: dict.roleAdmin,
  }[role];
}
