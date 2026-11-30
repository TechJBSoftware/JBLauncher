import { Home, Image, Archive, FileText, Hash, FileSearch, type LucideIcon } from "lucide-react";
import { AppRoute, useGlobalContext } from "../ctx";

interface ToolsProps {
  isClosed: boolean;
  hoverClass: string;
  logoColor: string;
}

interface ToolItem {
  route: AppRoute;
  label: string;
  Icon: LucideIcon;
}

const TOOL_ITEMS: ToolItem[] = [
  { route: AppRoute.Home, label: "Home", Icon: Home },
  { route: AppRoute.Images, label: "Images", Icon: Image },
  { route: AppRoute.Compress, label: "Compress", Icon: Archive },
  { route: AppRoute.TextFiles, label: "Text files", Icon: FileText },
  { route: AppRoute.Hash, label: "Hash", Icon: Hash },
  { route: AppRoute.FileSearch, label: "FileSearch", Icon: FileSearch },
];



const Tools = ({ isClosed, hoverClass, logoColor }: ToolsProps) => {
  const { currentRoute, setRoute } = useGlobalContext();


  const btnClass = `flex w-full cursor-pointer items-center rounded-lg px-3 py-2 text-left font-medium 
    transition-colors ${hoverClass} ${isClosed ? "justify-center" : "gap-3"}  ${logoColor}`;

  return (
    <nav aria-label="Tools" className="flex flex-col gap-1.5">
      {TOOL_ITEMS.map(({ route, label, Icon }) => {
        const isActive = currentRoute === route;

        return (
          <button
            key={route}
            type="button"
            aria-label={label}
            aria-current={isActive ? "page" : undefined}
            onClick={() => setRoute(route)}
            className={`${btnClass} ${
              isActive
                ? "bg-indigo-500/15 text-indigo-400"
                : `${hoverClass} ${logoColor}`
            }`}
          >
            <Icon className="h-5 w-5 shrink-0" />
            {!isClosed && <span className="whitespace-nowrap">{label}</span>}
          </button>
        );
      })}
    </nav>
  );
};

export default Tools;