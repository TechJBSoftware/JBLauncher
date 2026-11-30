import React from "react";
import ReactDOM from "react-dom/client";
import { GlobalContext } from "./ctx";
import App from "./App";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>

    <GlobalContext>
      <App/>
    </GlobalContext>

  </React.StrictMode>,
);