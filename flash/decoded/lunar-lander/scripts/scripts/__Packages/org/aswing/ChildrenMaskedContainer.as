class org.aswing.ChildrenMaskedContainer extends org.aswing.Container
{
   var children_mask_mc;
   var children_mc;
   var clipMasked;
   var clip_mc;
   var target_mc;
   function ChildrenMaskedContainer()
   {
      super();
   }
   function create()
   {
      super.create();
      this.children_mc = org.aswing.Component.creater.createMC(this.target_mc,"children_mc");
      this.children_mask_mc = org.aswing.Component.creater.createMC(this.target_mc,"children_mask_mc");
   }
   function initialize()
   {
      super.initialize();
      var _loc3_ = new org.aswing.graphics.Graphics(this.children_mask_mc);
      _loc3_.fillRectangle(new org.aswing.graphics.SolidBrush(0,100),0,0,1,1);
      this.children_mc.setMask(this.children_mask_mc);
      this.setClipMasked(this.clipMasked);
   }
   function paint(b)
   {
      this.children_mask_mc._x = b.x;
      this.children_mask_mc._y = b.y;
      this.children_mask_mc._width = b.width;
      this.children_mask_mc._height = b.height;
      super.paint(b);
   }
   function clearChildrenGraphics()
   {
      this.children_mc.clear();
   }
   function getChildrenGraphics()
   {
      return new org.aswing.graphics.Graphics(this.children_mc);
   }
   function createChildMC(nameStart)
   {
      return org.aswing.Component.creater.createMC(this.children_mc,nameStart);
   }
   function setClipMasked(m)
   {
      this.clipMasked = m;
      this.clip_mc._visible = this.clipMasked;
      this.children_mask_mc._visible = this.clipMasked;
      if(this.clipMasked)
      {
         this.target_mc.setMask(this.clip_mc);
         this.children_mc.setMask(this.children_mask_mc);
      }
      else
      {
         this.target_mc.setMask(null);
         this.children_mc.setMask(null);
      }
   }
}
