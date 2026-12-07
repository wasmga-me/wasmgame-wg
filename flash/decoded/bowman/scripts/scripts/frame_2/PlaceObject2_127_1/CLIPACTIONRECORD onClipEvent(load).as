onClipEvent(load){
   this._x = 800 + Math.random() * 2000;
   _root.mhaikei._x = this._x;
   _root.matohaikei._x = this._x;
   _root.taiyou._x = (this._x + 200) / 2;
   _root.hitoHP = 3000;
}
