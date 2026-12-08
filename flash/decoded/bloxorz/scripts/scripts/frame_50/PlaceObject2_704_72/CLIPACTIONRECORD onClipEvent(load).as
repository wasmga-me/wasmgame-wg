onClipEvent(load){
   this.swapDepths(_parent.i + 4);
   _parent.landmask.swapDepths(_parent.i + 7);
   this.setMask(_parent.landmask);
}
