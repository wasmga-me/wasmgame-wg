class org.aswing.dnd.DefaultDragImage implements org.aswing.dnd.DraggingImage
{
   var initiator;
   var target;
   var x;
   var y;
   function DefaultDragImage(dragInitiator)
   {
      this.initiator = dragInitiator;
      this.x = 0;
      this.y = 0;
   }
   function getImageWidth()
   {
      return this.initiator.getWidth();
   }
   function getImageHeight()
   {
      return this.initiator.getHeight();
   }
   function setCanvas(target)
   {
      this.target = target;
   }
   function switchToAcceptImage()
   {
      this.target.clear();
      var _loc4_ = this.getImageWidth();
      var _loc2_ = this.getImageHeight();
      var _loc3_ = new org.aswing.graphics.Graphics(this.target);
      _loc3_.drawRectangle(new org.aswing.graphics.Pen(org.aswing.ASColor.GRAY),this.x,this.y,_loc4_,_loc2_);
   }
   function switchToRejectImage()
   {
      this.target.clear();
      var _loc5_ = this.getImageWidth();
      var _loc4_ = this.getImageHeight();
      var _loc2_ = Math.min(_loc5_,_loc4_) - 2;
      var _loc3_ = new org.aswing.graphics.Graphics(this.target);
      _loc3_.drawLine(new org.aswing.graphics.Pen(org.aswing.ASColor.RED,2),this.x + 1,this.y + 1,this.x + 1 + _loc2_,this.y + 1 + _loc2_);
      _loc3_.drawLine(new org.aswing.graphics.Pen(org.aswing.ASColor.RED,2),this.x + 1 + _loc2_,this.y + 1,this.x + 1,this.y + 1 + _loc2_);
      _loc3_.drawRectangle(new org.aswing.graphics.Pen(org.aswing.ASColor.GRAY),this.x,this.y,_loc5_,_loc4_);
   }
}
