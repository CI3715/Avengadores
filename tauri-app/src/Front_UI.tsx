import { Fetchinador } from "./red";

import "./App.css";
import logo1 from './assets/dolar-de-saco.svg';



interface sidebarArg{
  titulo: string
}

function SideBarButton(){
  return(
    <div className="SideBar-Button">
      <div className="sidebar-iconito">
        <img src={logo1} alt="saco de monedas" />
      </div>
      <div className="sidebar-text">
        inicio
      </div>
    </div>
  );
}
function SideBar({titulo}: sidebarArg){
  return(
      <div className="sidebar">
          <p>{titulo}</p>
          <SideBarButton />
          <SideBarButton />
      </div>
  );
} 

function MainPage(){
  return(
    <div className="page">
      <p>page</p>
    </div>
  );
}

function Status(){
    const {data, loading, error, statusCode, latencia, verificar} = Fetchinador('http://127.0.0.1:3000/ping')
  return(
    <div>
      <h1> Cuentas Claras </h1>

      <button onClick={verificar} disabled={loading}>
        Verificar Conexión con el Servidor
      </button>

      <p>
        Estado:{" "}
        {loading ? "Verificando..." : data ? "Conectado" : error ? "Error" : "Desconectado"}
      </p>

      {data && (
        <ul>
          <li>Mensaje: {data.mensaje}</li>
          <li>Versión: {data.version}</li>
          <li>Latencia: {latencia} ms</li>
          <li>Código HTTP: {statusCode}</li>
        </ul>
      )}
      {error && <p>{error}</p>}
    </div>
  );
}
function App() {

  return(
    <div className="contenedores">
      <SideBar titulo="barra" />
      
      <MainPage />  
    </div>
  );
}

export default App