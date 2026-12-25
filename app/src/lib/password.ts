export const LONGEST = 127;

/** Why a new password cannot be used, or '' if it can. The engine has the same rules. */
export function passwordProblem(password: string, repeated: string): string {
  if (/[^ -~]/.test(password)) {
    return 'Use only letters without accents, digits and common symbols. PDF readers disagree about others.';
  }
  if (password.length > LONGEST) return `Use at most ${LONGEST} characters.`;
  if (repeated !== '' && repeated !== password) return 'The two passwords are not the same.';
  return '';
}
