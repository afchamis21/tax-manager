export interface ISession {
    user: IUser;
    expires_at: string;
}

export interface IUser {
    email: string;
    accent_color: string;
}