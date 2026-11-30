import JbTechLogo from "../../assets/jbtech";
import { useGlobalContext } from "../../ctx";

const HomeView = () => {
  const { isDark, userInfo } = useGlobalContext();

  const logoColor = isDark ? "text-gray-50" : "text-neutral-800";

	return(
		<div>
			<JbTechLogo colorClass={logoColor} className="inline-block h-120 w-120 hover:scale-105 transition-transform"/>
			
			<div className="flex flex-col gap-y-2">
				<p className="text-6xl font-semibold">Welcome back {userInfo.getName()}</p>
      	<p className="text-sm opacity-75">JB Tech - JBLauncher</p>		
    	</div>
    </div>
	);
}

export default HomeView;