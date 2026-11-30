import { createContext, useContext, useState, type ReactNode } from "react";

export enum AppRoute {
  Home = "home",
  Images = "images",
  Compress = "compress",
  TextFiles = "text-files",
  Hash = "hash",
  FileSearch = "file-search",
  Settings = "settings",
}

export interface UserContext {
  userName: string;
  userId: number;
  getName: () => string;
  getId: () => number;
}

export interface LauncherModuleConfig {
  isCommandBarEnabled: boolean;
  //shortcut: string;
  toggleCommandBar: () => void;
}

export interface ThemeContextType {
  isDark: boolean;
  currentRoute: AppRoute;
  userInfo: UserContext;
  launcherConfig: LauncherModuleConfig;
  isModeDark: () => boolean;
  toggleTheme: () => void;
  setRoute: (route: AppRoute) => void;
  getUser: () => UserContext;
}

const ThemeCtx = createContext<ThemeContextType | null>(null);

export const GlobalContext = ({ children }: { children: ReactNode }) => {
  const [isDark, setIsDark] = useState<boolean>(false);
  const [currentRoute, setCurrentRoute] = useState<AppRoute>(AppRoute.Home);
  const [isCommandBarEnabled, setIsCommandBarEnabled] = useState<boolean>(true);
  const [userName] = useState<string>("Example");
  const [userId] = useState<number>(1);

  const toggleTheme = () => {
    setIsDark((prev) => !prev);
  };

  const setRoute = (route: AppRoute) => {
    setCurrentRoute(route);
  };

  const toggleCommandBar = () => {
    setIsCommandBarEnabled((prev) => !prev);
  };

  const isModeDark = () => isDark;

  const userInfo: UserContext = {
    userName,
    userId,
    getName: () => userName,
    getId: () => userId,
  };

  const launcherConfig: LauncherModuleConfig = {
    isCommandBarEnabled,
    //shortcut: "Alt+Space", not yet
    toggleCommandBar,
  };

  const getUser = () => userInfo;

  return (
    <ThemeCtx.Provider
      value={{
        isDark,
        currentRoute,
        userInfo,
        launcherConfig,
        isModeDark,
        toggleTheme,
        setRoute,
        getUser,
      }}
    >
      {children}
    </ThemeCtx.Provider>
  );
};

export const useGlobalContext = () => {
  const ctx = useContext(ThemeCtx);
  if (!ctx) {
    throw new Error("Cannot use the useGlobalContext out of GlobalContext");
  }
  return ctx;
};