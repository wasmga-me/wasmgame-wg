class org.aswing.border.EmptyBorder extends org.aswing.border.DecorateBorder
{
   var insets;
   function EmptyBorder(interior, insets)
   {
      super(interior);
      this.insets = new org.aswing.Insets();
      this.insets.addInsets(insets);
   }
   function getBorderInsetsImp(c, bounds)
   {
      return this.getInsets();
   }
   function getInsets()
   {
      return new org.aswing.Insets(this.insets.top,this.insets.left,this.insets.bottom,this.insets.right);
   }
   function setInsets(insets)
   {
      this.insets = new org.aswing.Insets(insets.top,insets.left,insets.bottom,insets.right);
   }
}
