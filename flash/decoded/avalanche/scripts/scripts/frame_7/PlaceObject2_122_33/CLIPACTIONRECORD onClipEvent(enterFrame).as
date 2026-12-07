onClipEvent(enterFrame){
   if(_global.gpause != true)
   {
      if(gotime == true)
      {
         _Y = _Y - 0.35;
      }
      if(this.hitTest(_root.char._x,_root.char._y + _root.char._height / 4,true))
      {
         _root.char.dead = true;
      }
   }
}
