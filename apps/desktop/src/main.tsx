import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { AgentEventsProvider } from "./context/AgentEventsContext";
import "./index.css";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <AgentEventsProvider>
      <App />
    </AgentEventsProvider>
  </React.StrictMode>,
);
