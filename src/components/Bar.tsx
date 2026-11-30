import { useState } from "react";
import { Moon, Sun, Settings } from "lucide-react";
import { useGlobalContext } from "../ctx";

import JbTechLogo from "../assets/jbtech";

import Tools from "./Tools";

const Bar = () => {
  const { isDark, toggleTheme } = useGlobalContext();
  const [isClosed, setIsClosed] = useState(true);

  const barColor = isDark
    ? "bg-neutral-900 text-gray-50"
    : "bg-gray-200 text-neutral-800";
  const logoColor = isDark ? "text-gray-50" : "text-neutral-800";
  const hoverClass = isDark ? "hover:bg-white/10" : "hover:bg-neutral-900/10";

  return (
    <aside
      className={`flex h-screen flex-col overflow-hidden p-4 transition-[width] 
      duration-300 ease-in-out ${isClosed ? "w-24" : "w-64"} ${barColor}`}
    >
      <div className="flex flex-col gap-6">

        {/* Logo */}
        <div className="flex items-center gap-3">
          <button
            type="button"
            onClick={() => setIsClosed((prev) => !prev)}
            aria-label={isClosed ? "Open Bar" : "Close Bar"}
            className="w-fit shrink-0 cursor-pointer mx-2 transition-transform hover:scale-125"
          >
            <JbTechLogo colorClass={logoColor} className="h-12 w-12" />
          </button>

          <span
            className={`whitespace-nowrap text-xl font-semibold transition-all duration-200 ${
              isClosed ? "w-0 overflow-hidden opacity-0" : "ml-2 w-auto opacity-100"
            }`}
          >
            JBLauncher
          </span>
        </div>

        {/* Tools */}
        <div className= "flex flex-col gap-2">
          <Tools isClosed={isClosed} hoverClass={hoverClass} logoColor={logoColor}/>
        </div>
      </div>

      {/* Dark/Light Theme */}
      <div className="mt-auto flex w-full flex-col gap-2">
        <button
          type="button"
          onClick={toggleTheme}
          aria-label={isDark ? "Change to light theme" : "Change to dark theme"}
          className={`flex w-full cursor-pointer items-center rounded-lg px-3 py-2 text-left font-medium transition-colors ${hoverClass} ${
            isClosed ? "justify-center" : "gap-3"
          }`}
        >
          {isDark ? (
            <Sun className={`h-5 w-5 shrink-0 ${logoColor}`} />
          ) : (
            <Moon className={`h-5 w-5 shrink-0 ${logoColor}`} />
          )}
          {!isClosed && (
            <span className="whitespace-nowrap">
              {isDark ? "Light theme" : "Dark theme"}
            </span>
          )}
        </button>

        {/* Settings */}
        <button
          type="button"
          aria-label="Settings"
          className={`flex w-full cursor-pointer items-center rounded-lg px-3 py-2 text-left font-medium transition-colors ${hoverClass} ${
            isClosed ? "justify-center" : "gap-3"
          }`}
        >
          <Settings className={`h-5 w-5 shrink-0 ${logoColor}`} />
          {!isClosed && <span className="whitespace-nowrap">Settings</span>}
        </button>
      </div>
    </aside>
  );
};

export default Bar;