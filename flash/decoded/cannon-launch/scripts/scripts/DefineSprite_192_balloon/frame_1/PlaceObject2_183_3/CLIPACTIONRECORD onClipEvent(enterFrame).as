onClipEvent(enterFrame){
   sp += acc;
   if(Math.abs(sp) > max)
   {
      acc = - acc;
   }
   _Y = _Y + sp;
   rsp += racc;
   if(Math.abs(rsp) > rmax)
   {
      racc = - racc;
   }
   _rotation = _rotation + rsp;
}
