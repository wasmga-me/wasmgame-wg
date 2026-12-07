class Queue
{
   var First;
   var Last;
   var Elements = 0;
   function Queue()
   {
   }
   function Enqueue(data)
   {
      var _loc2_ = new ListNode(data);
      if(this.Last == null)
      {
         this.First = this.Last = _loc2_;
      }
      else
      {
         _loc2_.Prev = this.Last;
         this.Last = this.Last.Next = _loc2_;
      }
      this.Elements++;
   }
   function Dequeue()
   {
      var _loc2_ = this.First.Data;
      this.First = this.First.Next;
      this.First.Prev = null;
      this.Elements--;
      if(this.Elements == 0)
      {
         this.Last = null;
      }
      return _loc2_;
   }
   function Clear()
   {
      this.First = this.Last = null;
      this.Elements = 0;
   }
}
