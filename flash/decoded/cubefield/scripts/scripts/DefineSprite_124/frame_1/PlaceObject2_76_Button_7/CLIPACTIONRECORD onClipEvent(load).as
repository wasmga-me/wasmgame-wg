onClipEvent(load){
   function __f_click(eventObj)
   {
      if(_root.cubeField.Idle)
      {
         _parent._visible = false;
         _root.ship.Show();
         _root.cubeField.Begin();
      }
   }
   this.addEventListener("click",__f_click);
}
