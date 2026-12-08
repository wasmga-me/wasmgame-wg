onClipEvent(enterFrame){
   point = new Object({x:0,y:0});
   localToGlobal(point);
   _root.point = point;
}
