import "server-only";

export const ACCESS_COOKIE = "toph_access";
export const REFRESH_COOKIE = "toph_refresh";

export type Account = {
  accountId: number;
  userName: string;
  role: "Player" | "Administrator";
  status: "Active" | "Suspended";
};
export type Session = {
  accessToken: string;
  expiresAt: string;
  refreshToken: string;
  refreshExpiresAt: string;
  account: Account;
};

export const apiUrl = process.env.TOPH_API_INTERNAL_URL ??
  (process.env.NODE_ENV === "production"
    ? "https://toph-api.vira.ia.br"
    : "http://127.0.0.1:8080");
