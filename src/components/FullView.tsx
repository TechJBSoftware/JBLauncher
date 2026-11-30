import { type ReactNode } from "react";
import { AppRoute, useGlobalContext } from "../ctx";

import Bar from "./Bar";

//Views
import HomeView from "./views/HomeView";
import ImagesView from "./views/ImagesView";
import CompressView from "./views/CompressView";
import TextFilesView from "./views/TextFilesView";
import HashView from "./views/HashView";
import FileSearchView from "./views/FileSearchView";
import SettingsView from "./views/SettingsView";

const VIEWS: Record<AppRoute, ReactNode> = {
  [AppRoute.Home]: <HomeView />,
  [AppRoute.Images]: <ImagesView />,
  [AppRoute.Compress]: <CompressView />,
  [AppRoute.TextFiles]: <TextFilesView />,
  [AppRoute.Hash]: <HashView />,
  [AppRoute.FileSearch]: <FileSearchView />,
  [AppRoute.Settings]: <SettingsView />,
};

const FullView = () => {
  const { isDark, currentRoute } = useGlobalContext();
  const theme = isDark ? "bg-neutral-800 text-white" : "bg-gray-50 text-black";

  return (
    <div className={`flex h-screen w-screen transition-colors ${theme}`}>
      <Bar/>
    
      <main className={`flex flex-col h-screen w-full text-center ${theme} justify-center items-center gap-y-10`}> 
        {VIEWS[currentRoute]} 
      </main>
    
    </div>
  );
};

export default FullView;