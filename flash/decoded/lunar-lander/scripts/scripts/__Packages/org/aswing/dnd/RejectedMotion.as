class org.aswing.dnd.RejectedMotion implements org.aswing.dnd.DropMotion
{
   var dragMC;
   var initiatorPos;
   var timer;
   function RejectedMotion()
   {
      this.timer = new org.aswing.util.EnterFrameImpulser(1);
      this.timer.addActionListener(this.__enterFrame,this);
   }
   function startNewMotion(dragInitiator, dragMC)
   {
      this.dragMC = dragMC;
      this.initiatorPos = dragInitiator.getGlobalLocation();
      if(this.initiatorPos == null)
      {
         this.initiatorPos = new org.aswing.geom.Point();
      }
      this.timer.start();
   }
   function startMotionAndLaterRemove(dragInitiator, dragMC)
   {
      var _loc1_ = new org.aswing.dnd.RejectedMotion();
      _loc1_.startNewMotion(dragInitiator,dragMC);
   }
   function __enterFrame()
   {
      if(!org.aswing.util.MCUtils.isMovieClipExist(this.dragMC))
      {
         this.timer.stop();
         return undefined;
      }
      var _loc3_ = 0.25;
      var _loc2_ = new org.aswing.geom.Point(this.dragMC._x,this.dragMC._y);
      this.dragMC._parent.localToGlobal(_loc2_);
      _loc2_.x += (this.initiatorPos.x - _loc2_.x) * _loc3_;
      _loc2_.y += (this.initiatorPos.y - _loc2_.y) * _loc3_;
      if(_loc2_.distance(this.initiatorPos) < 1)
      {
         this.dragMC.removeMovieClip();
         this.timer.stop();
         return undefined;
      }
      this.dragMC._parent.globalToLocal(_loc2_);
      this.dragMC._alpha += (4 - this.dragMC._alpha) * _loc3_;
      this.dragMC._x = _loc2_.x;
      this.dragMC._y = _loc2_.y;
   }
}
