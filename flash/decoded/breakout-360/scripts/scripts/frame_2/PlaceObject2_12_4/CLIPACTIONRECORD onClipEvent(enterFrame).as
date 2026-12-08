onClipEvent(enterFrame){
   this._x = _root._xmouse;
   this._y = _root._ymouse;
   if(_root.showmouse)
   {
      this._visible = true;
   }
   else
   {
      this._visible = false;
   }
}
