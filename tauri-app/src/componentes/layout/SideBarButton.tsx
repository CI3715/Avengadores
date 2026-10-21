// SideBarButton.tsx — Botón individual de la barra lateral (ícono + texto). Debería recibir por props el texto, el ícono y el onClick de navegación.
import logo1 from '../../assets/dolar-de-saco.svg';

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

export default SideBarButton
