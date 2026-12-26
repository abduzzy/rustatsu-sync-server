/** What is wrong with a new password, or an empty text. */
export function newPasswordProblem(password: string, repeated: string): string {
  if (password.length < 8 || password.length > 32) {
    return 'The password must have 8 to 32 characters.'
  }
  return password === repeated ? '' : 'The two passwords are different.'
}
