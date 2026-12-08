class org.aswing.border.DecorateBorder implements org.aswing.border.Border
{
   var interior;
   function DecorateBorder(interior)
   {
      this.interior = interior;
   }
   function setInterior(interior)
   {
      this.interior = interior;
   }
   function getInterior(Void)
   {
      return this.interior;
   }
   function paintBorderImp(com, g, bounds)
   {
   }
   function uninstallBorderImp(com)
   {
   }
   function getBorderInsetsImp(c, bounds)
   {
      return new org.aswing.Insets();
   }
   function paintBorder(c, g, bounds)
   {
      this.paintBorderImp(c,g,bounds);
      var _loc4_;
      if(this.getInterior() != null)
      {
         _loc4_ = this.getBorderInsetsImp(c,bounds).getInsideBounds(bounds);
         this.getInterior().paintBorder(c,g,_loc4_);
      }
   }
   function uninstallBorder(c)
   {
      this.uninstallBorderImp(c);
      if(this.getInterior() != null)
      {
         this.getInterior().uninstallBorder(c);
      }
   }
   function getBorderInsets(c, bounds)
   {
      var _loc2_ = this.getBorderInsetsImp(c,bounds);
      var _loc3_;
      if(this.getInterior() != null)
      {
         _loc3_ = _loc2_.getInsideBounds(bounds);
         _loc2_.addInsets(this.getInterior().getBorderInsets(c,_loc3_));
      }
      return _loc2_;
   }
}
