class org.aswing.plaf.basic.icon.FrameCloseIcon extends org.aswing.plaf.basic.icon.FrameIcon
{
   var getColor;
   var width;
   function FrameCloseIcon()
   {
      super(org.aswing.plaf.basic.icon.FrameIcon.DEFAULT_ICON_WIDTH);
   }
   function paintIcon(com, g, x, y)
   {
      var _loc2_ = this.width / 2;
      g.drawLine(new org.aswing.graphics.Pen(this.getColor(),_loc2_ / 3),x + (this.width - _loc2_) / 2,y + (this.width - _loc2_) / 2,x + (this.width + _loc2_) / 2,y + (this.width + _loc2_) / 2);
      g.drawLine(new org.aswing.graphics.Pen(this.getColor(),_loc2_ / 3),x + (this.width - _loc2_) / 2,y + (this.width + _loc2_) / 2,x + (this.width + _loc2_) / 2,y + (this.width - _loc2_) / 2);
   }
}
