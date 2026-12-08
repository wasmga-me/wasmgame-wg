class org.aswing.EmptyLayout implements org.aswing.LayoutManager
{
   function EmptyLayout()
   {
   }
   function addLayoutComponent(comp, constraints)
   {
   }
   function removeLayoutComponent(comp)
   {
   }
   function preferredLayoutSize(target)
   {
      return target.getSize();
   }
   function minimumLayoutSize(target)
   {
      return new org.aswing.geom.Dimension(0,0);
   }
   function maximumLayoutSize(target)
   {
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
   function layoutContainer(target)
   {
   }
   function getLayoutAlignmentX(target)
   {
      return 0;
   }
   function getLayoutAlignmentY(target)
   {
      return 0;
   }
   function invalidateLayout(target)
   {
   }
}
