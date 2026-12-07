onClipEvent(enterFrame){
   _X = _parent.ball._x;
   _alpha = 100 - int((_parent.yeti._y - _parent.ball._y) / 5);
}
