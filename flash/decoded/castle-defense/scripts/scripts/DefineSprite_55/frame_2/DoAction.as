SQ1._x += this.xwalk;
SQ1._y += this.ywalk;
this.xwalk += this.xacc;
this.ywalk += this.yacc;
if(this.xwalk > 5)
{
   this.xacc = - random(10) / 20;
}
if(this.xwalk < -5)
{
   this.xacc = random(10) / 20;
}
if(this.ywalk > 5)
{
   this.yacc = - random(10) / 20;
}
if(this.ywalk < -5)
{
   this.yacc = random(10) / 20;
}
if(SQ1._x < -100)
{
   this.xacc = 0.2;
}
if(SQ1._x > 100)
{
   this.xacc = -0.2;
}
if(SQ1._y < -100)
{
   this.yacc = 0.2;
}
if(SQ1._y > 100)
{
   this.yacc = -0.2;
}
