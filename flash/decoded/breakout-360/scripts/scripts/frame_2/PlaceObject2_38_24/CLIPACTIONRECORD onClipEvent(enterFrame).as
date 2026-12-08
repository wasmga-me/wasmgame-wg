onClipEvent(enterFrame){
   if(this._visible)
   {
      Mouse.show();
      _root.showmouse = false;
   }
   if(jump)
   {
      wabber(0.8,120,120,0.1);
   }
   else
   {
      wabber(0.8,100,100,0.1);
   }
}
